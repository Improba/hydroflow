"""Exercise the explicit campaign CLI against the isolated Slurm node."""

from datetime import datetime
import json
import re
import time

from slurm_support import BINARIES, docker, json_file, node_command, record, require, sha256


STAGING = "/trial"
CLI = f"{STAGING}/bin/hydroflow"
INPUT = f"{STAGING}/inputs/campaign.json"
BATCH = f"{STAGING}/batch"
HELD = f"{STAGING}/held"
COLLECTED = f"{STAGING}/collected"
COPIED = f"{STAGING}/copied"
REPLAYED = f"{STAGING}/replayed"
STUDY_LIMIT_MS = 30_000
EXTENDED_TASKS = 12


def read_json(path):
    return json.loads(path.read_bytes())


def fixture(study, count, evidence):
    inputs = evidence / "inputs"
    inputs.mkdir()
    base = read_json(study)
    base["name"] = "A03 dry-front campaign replay"
    base["numerics"].update(threads=1, max_runtime_ms=STUDY_LIMIT_MS)
    json_file(inputs / "base.json", base)
    roughness = base["numerics"]["manning"]["default"]
    original = roughness["n"]
    roughness.update(n=0.04, source="Synthetic roughness variation for the local Slurm campaign trial")
    json_file(inputs / "rougher.json", base)
    ids = ["base", "rougher"] if count == 2 else [f"variant-{i + 1}" for i in range(count)]
    names = ["base.json", "rougher.json"]
    runs = [{"id": name, "study": names[i % len(names)]} for i, name in enumerate(ids)]
    json_file(inputs / "campaign.json", {"schema_version": 1, "max_parallel": 1, "runs": runs})
    details = {
        "manning_n": {"base": original, "rougher": roughness["n"]},
        "sha256": {path.name: sha256(path) for path in sorted(inputs.iterdir())},
        "duration_s": base["conditions"]["duration_s"],
        "ids": ids,
    }
    return inputs, details


def stage(container, binaries, inputs):
    docker("exec", container, "install", "-d", "-o", "hydroflow", STAGING, f"{STAGING}/inputs")
    docker("exec", container, "install", "-d", f"{STAGING}/bin")
    for name in BINARIES:
        docker("cp", binaries / name, f"{container}:{STAGING}/bin/{name}")
    for path in sorted(inputs.iterdir()):
        docker("cp", path, f"{container}:{STAGING}/inputs/{path.name}")


def cli(container, evidence, label, *args, exit_code=0):
    result = node_command(container, CLI, *args, check=False)
    (evidence / f"{label}.json").write_text(result.stdout, encoding="utf-8")
    (evidence / f"{label}.stderr").write_text(result.stderr, encoding="utf-8")
    require(result.returncode == exit_code,
            f"{label} exited with {result.returncode}, expected {exit_code}: {result.stderr.strip()}")
    return json.loads(result.stdout)


def campaign(container, evidence, label, *args, **options):
    return cli(container, evidence, label, "campaign", "slurm", *args, **options)


def scheduler_jobs(container, evidence, label):
    result = node_command(container, "scontrol", "--oneliner", "show", "job", check=False)
    record(evidence / f"{label}.log", result)
    require(result.returncode == 0 or "No jobs in the system" in result.stdout + result.stderr,
            f"could not check scheduler jobs: {result.stderr.strip()}")
    return result.stdout.strip()


def check_mapping(task_map, ids):
    tasks = task_map["tasks"]
    require(task_map["schema_version"] == 1 and task_map["max_parallel"] == 1
            and task_map["cpus_per_task"] == 1 and task_map["time_limit_minutes"] == 2,
            "unexpected array resource settings")
    require([task["id"] for task in tasks] == ids
            and [task["index"] for task in tasks] == list(range(len(ids)))
            and len({task["run_id"] for task in tasks}) == len(tasks),
            "array map does not match the ordered fixture")
    require(all(re.fullmatch(r"batch-[a-f0-9]{32}-[0-9]+", task["run_id"])
                and task["threads"] == 1 and task["max_runtime_ms"] == STUDY_LIMIT_MS for task in tasks),
            "unexpected run IDs or study resource bindings")
    return tasks


def check_rows(report, job_id, tasks):
    require(report["job_id"] == job_id, "CLI returned a different job ID")
    rows = report["tasks"]
    require(len(rows) == len(tasks) and all(
        all(row[key] == task[key] for key in ("index", "id", "run_id"))
        for row, task in zip(rows, tasks)
    ), "CLI task rows differ from the batch mapping")
    return rows


def submit(container, evidence, label, batch, tasks, scheduler, *options):
    submission = campaign(container, evidence, label, "submit", batch, *options)
    job = submission["job_id"]
    require(type(job) is int and job > 0, "CLI returned an invalid Slurm job ID")
    scheduler[label] = submission
    check_rows(submission, job, tasks)
    return job


def reject_changed_input(container, evidence, first):
    before = scheduler_jobs(container, evidence, "before-changed-input")
    study = f"{BATCH}/{first['study']}"
    backup = f"{STAGING}/study-backup.json"
    node_command(container, "cp", "-p", study, backup)
    try:
        node_command(container, "sh", "-c", 'printf " " >>"$1"', "study-control", study)
        result = node_command(
            container, CLI, "campaign", "slurm", "submit", BATCH, "--hold", check=False,
        )
        record(evidence / "changed-input.log", result)
        require(result.returncode == 1 and not result.stdout.strip() and "inventory" in result.stderr,
                "changed study input was accepted for submission")
        after = scheduler_jobs(container, evidence, "after-changed-input")
        require(before == after, "changed study input reached the scheduler")
        return {"exit_code": result.returncode, "scheduler_unchanged": True, "rejected": True}
    finally:
        node_command(container, "mv", backup, study)


def scheduler_status(container, evidence, job, phase, tasks, state):
    for task in tasks:
        result = node_command(
            container, "scontrol", "--oneliner", "show", "job", f"{job}_{task['index']}",
        )
        record(evidence / f"{phase}-{task['index']}.log", result)
        observed = dict(re.findall(r"(?:^| )(\w+)=(\S+)", result.stdout))
        require(observed.get("ArrayJobId") == str(job) and observed.get("JobState") == state,
                f"Slurm did not independently confirm {state} for task {task['index']}")
        if state == "COMPLETED":
            require(observed.get("ArrayTaskId") == str(task["index"]) and observed.get("ExitCode") == "0:0"
                    and observed.get("NumCPUs") == "1" and observed.get("TimeLimit") == "00:02:00",
                    "unexpected Slurm task allocation, time limit or exit code")
        if state == "PENDING":
            require(observed.get("Reason") == "JobHeldUser", "pending array is not held by its owner")


def wait_for_state(container, evidence, phase, batch, job, tasks, terminal, active, timeout):
    deadline = time.monotonic() + timeout
    with (evidence / f"{phase}-observations.jsonl").open("w", encoding="utf-8") as log:
        while time.monotonic() < deadline:
            response = campaign(container, evidence, phase, "status", batch)
            log.write(json.dumps(response) + "\n")
            log.flush()
            states = [row["state"] for row in check_rows(response, job, tasks)]
            require(all(state in active | {terminal} for state in states),
                    f"job {job} returned unexpected states {states}")
            require(states.count("RUNNING") <= 1, f"job {job} exceeded its concurrency cap")
            if all(state == terminal for state in states):
                return response
            time.sleep(0.5)
    raise RuntimeError(f"Slurm job {job} did not reach {terminal}")


def cancel_held(container, evidence, tasks, scheduler):
    job = submit(container, evidence, "held-submission", HELD, tasks, scheduler, "--hold")
    pending = campaign(container, evidence, "held-pending", "status", HELD)
    require(all(row["state"] == "PENDING" for row in check_rows(pending, job, tasks)),
            "separate held job was not pending")
    scheduler_status(container, evidence, job, "scheduler-held", tasks, "PENDING")
    cancelled = campaign(container, evidence, "cancel-request", "cancel", HELD)
    check_rows(cancelled, job, tasks)
    confirmed = wait_for_state(
        container, evidence, "cancelled", HELD, job, tasks, "CANCELLED", {"PENDING"}, 15,
    )
    scheduler_status(container, evidence, job, "scheduler-cancelled", tasks, "CANCELLED")
    collected = campaign(
        container, evidence, "cancelled-collection", "collect", HELD, f"{STAGING}/cancelled", exit_code=1,
    )
    require(all(row["collection"] == "cancelled" and row["archive"] is None
                for row in check_rows(collected, job, tasks)), "held tasks were not collected as cancelled")
    return {"job_id": job, "confirmation": confirmed, "collection": collected}


def collection_control(container, evidence, job, tasks, expected):
    target = f"{STAGING}/control-{expected}"
    report = campaign(container, evidence, f"{expected}-collection", "collect", BATCH, target, exit_code=1)
    first, *siblings = check_rows(report, job, tasks)
    require(first["state"] == "COMPLETED" and first["collection"] == expected
            and first["archive"] is None and first["error"], f"collection did not report {expected} output")
    node_command(container, "test", "!", "-e", f"{target}/{first['run_id']}")
    require(all(row["collection"] == "verified" for row in siblings),
            "collection lost successful siblings during the negative control")
    return report


def reject_invalid_archives(container, evidence, job, tasks, controls):
    path = f"{BATCH}/submission/runs/{tasks[0]['run_id']}"
    moved = f"{STAGING}/missing-archive"
    node_command(container, "mv", path, moved)
    try:
        controls["missing_output"] = collection_control(container, evidence, job, tasks, "missing")
    finally:
        node_command(container, "mv", moved, path)
    file = f"{path}/events.jsonl"
    original = f"{STAGING}/events-backup.jsonl"
    node_command(container, "cp", "-p", file, original)
    try:
        node_command(container, "sh", "-c", 'printf x | dd of="$1" bs=1 count=1 conv=notrunc status=none',
                     "archive-control", file)
        controls["changed_archive"] = collection_control(container, evidence, job, tasks, "invalid")
    finally:
        node_command(container, "mv", original, file)


def fields(manifest):
    field_inventory = [entry for entry in manifest["artefacts"] if entry["kind"] == "field"]
    require(any("/c/" in entry["path"] for entry in field_inventory), "archive lacks field chunks")
    return field_inventory


def inspect(container, evidence, label, root, run_id):
    return cli(container, evidence, label, "--root", root, "inspect", run_id)


def verify_collections(container, evidence, job, tasks, commit):
    collected = campaign(container, evidence, "collection", "collect", BATCH, COLLECTED)
    verified = []
    intervals = []
    for row, task in zip(check_rows(collected, job, tasks), tasks):
        run_id = row["run_id"]
        require(row["state"] == "COMPLETED" and row["collection"] == "verified"
                and row["archive"] == f"{COLLECTED}/{run_id}", "collection did not verify a completed task")
        manifest = inspect(container, evidence, f"archive-{row['index']}", COLLECTED, run_id)
        require(manifest["state"] == "completed" and manifest["run_id"] == run_id
                and manifest["model"] == "swe_2d" and manifest["engine"]["commit"] == commit
                and manifest["resolved_study_sha256"] == task["resolved_study_sha256"]
                and manifest["resources"]["cpu_threads"] == task["threads"],
                "independently verified archive does not match the scheduled task")
        times = manifest["timestamps"]
        start, end = [datetime.fromisoformat(times[key]) for key in ("started_at", "finished_at")]
        intervals.append((start, end))
        require(start <= end, "archive reports an invalid worker interval")
        verified.append({
            **row, "resolved_study_sha256": manifest["resolved_study_sha256"], "timestamps": times,
            "field_inventory": fields(manifest), "archive_inventory_verified": True,
        })
    ordered = sorted(intervals)
    require(all(left[1] <= right[0] for left, right in zip(ordered, ordered[1:])),
            "verified worker intervals overlapped with a concurrency cap of one")
    require(verified[0]["field_inventory"] != verified[1]["field_inventory"],
            "the declared roughness change did not produce different field hashes")
    return verified


def replay(container, evidence, first, commit):
    run_id = first["run_id"]
    node_command(container, "mkdir", COPIED)
    node_command(container, "cp", "-a", f"{COLLECTED}/{run_id}", COPIED)
    node_command(container, "rm", "-r", "--", BATCH, COLLECTED, f"{STAGING}/inputs")
    copied = inspect(container, evidence, "copied-archive", COPIED, run_id)
    require(copied["resolved_study_sha256"] == first["resolved_study_sha256"]
            and fields(copied) == first["field_inventory"],
            "copied archive differs from the verified original")
    run = cli(container, evidence, "replay-run", "--root", REPLAYED, "run",
              f"{COPIED}/{run_id}/study.resolved.json")
    verified = inspect(container, evidence, "replay-archive", REPLAYED, run["run_id"])
    require(verified == run and run["state"] == "completed" and run["engine"] == copied["engine"]
            and run["engine"]["commit"] == commit and run["run_id"] != run_id
            and run["resolved_study_sha256"] == first["resolved_study_sha256"]
            and fields(run) == first["field_inventory"], "replay field inventory or provenance differs")
    return {
        "source_run_id": run_id, "run_id": run["run_id"], "field_hashes_match": True,
        "field_count": len(fields(run)), "resolved_study_sha256": run["resolved_study_sha256"],
        "source_archive_inventory_verified": True, "replay_archive_inventory_verified": True,
    }


def collect_job_logs(container, evidence, directory):
    result = node_command(container, "find", directory, "-type", "f", "-name", "slurm-*.out", check=False)
    for path in sorted(result.stdout.splitlines()):
        name = path.removeprefix(f"{STAGING}/").replace("/", "-")
        docker("cp", f"{container}:{path}", evidence / name, check=False)


def run_workflow(container, binaries, study, commit, evidence, summary, count):
    started = time.monotonic()
    workflow = summary["workflow"] = {"task_count": count}
    inputs, details = fixture(study, count, evidence)
    summary["fixture"]["campaign"] = details
    stage(container, binaries, inputs)
    task_map = campaign(container, evidence, "prepare", "prepare", INPUT, BATCH)
    tasks = check_mapping(task_map, details["ids"])
    workflow["resources"] = {key: task_map[key] for key in (
        "max_parallel", "cpus_per_task", "time_limit_minutes",
    )}
    docker("cp", f"{container}:{BATCH}/array.sh", evidence / "array.sh")
    require(f"#SBATCH --array=0-{count - 1}%1\n" in (evidence / "array.sh").read_text(),
            "scheduled job script lacks the requested concurrency cap")
    # Keep cancellation bounded to the minimum pair even during the scale replay.
    held_input = INPUT
    if count > 2:
        held_input = f"{STAGING}/inputs/held.json"
        held_campaign = read_json(inputs / "campaign.json")
        held_campaign["runs"] = held_campaign["runs"][:2]
        json_file(inputs / "held.json", held_campaign)
        docker("cp", inputs / "held.json", f"{container}:{held_input}")
    held_map = campaign(container, evidence, "held-prepare", "prepare", held_input, HELD)
    held_tasks = check_mapping(held_map, details["ids"][:2])
    controls = workflow["controls"] = {}
    controls["changed_input"] = reject_changed_input(container, evidence, tasks[0])
    workflow["cancelled"] = cancel_held(container, evidence, held_tasks, summary["scheduler"])
    array_start = time.monotonic()
    job = submit(container, evidence, "array-submission", BATCH, tasks, summary["scheduler"])
    workflow["terminal"] = wait_for_state(
        container, evidence, "array", BATCH, job, tasks, "COMPLETED",
        {"PENDING", "RUNNING", "COMPLETING", "CONFIGURING"}, 60 + 10 * count,
    )
    workflow["array_wall_time_s"] = time.monotonic() - array_start
    scheduler_status(container, evidence, job, "scheduler-completed", tasks, "COMPLETED")
    collect_job_logs(container, evidence, BATCH)
    reject_invalid_archives(container, evidence, job, tasks, controls)
    workflow["tasks"] = verify_collections(container, evidence, job, tasks, commit)
    workflow["cap_verified"] = True
    workflow["replay"] = replay(container, evidence, workflow["tasks"][0], commit)
    workflow["wall_time_s"] = time.monotonic() - started
