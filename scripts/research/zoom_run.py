"""One horizontal replay request. The measured interval ends after numerical publication."""

import os
from pathlib import Path
import signal
import subprocess
import sys
import time

import zoom_ledger as ledger
import zoom_scores as scores
from zoom_study import digest, grid, read, require, study, verify, write
from zoom_trace import read_history, trace_env

now = time.monotonic_ns


def invoke(binary, folder, data, traced=True, allow_refusal=False):
    folder.mkdir()
    start = now()
    pin = write(folder / "study.json", data)
    env = os.environ.copy()
    if traced:
        env.update(trace_env(folder / "history.bin"))
    store = folder / "store"
    prepared = now()
    with (folder / "response.json").open("xb") as out, (folder / "stderr").open("xb") as err:
        code = subprocess.call([binary, "--root", store, "run", folder / "study.json"],
                               env=env, stdout=out, stderr=err, cwd=folder)
    published = now()
    if code and not (allow_refusal and code == 1):
        raise RuntimeError(f"CLI exit {code} at {folder}: {(folder / 'stderr').read_text()[-500:]}")
    manifests = list(store.glob("run-*/manifest.json"))
    require(len(manifests) == 1, f"Missing or ambiguous publication in {folder}")
    run = manifests[0].parent
    manifest = read(manifests[0])
    require(manifest["run_id"] == run.name and manifest["exit_code"] == code, "Wrong CLI publication")
    require(manifest["state"] == ("failed" if code else "completed"), "Unexpected terminal state")
    record = dict(id=run.name, start=start, prepared=prepared, published=published, exit=code,
                  request_sha256=pin, manifest_sha256=digest(manifests[0]),
                  resolved_sha256=manifest["resolved_study_sha256"],
                  archive_bytes=sum(p.stat().st_size for p in run.rglob("*") if p.is_file()))
    if traced:
        record["history_bytes"] = (folder / "history.bin").stat().st_size
    return run, record


def load_bound(folder, record, complete=True):
    history = read_history(folder / "history.bin", include_state=complete, include_walls=complete)
    require(history.run_id == record["id"] and history.study_sha256 == record["resolved_sha256"],
            "Trace belongs to a different study or run")
    return history


def execute(binary, folder, name, start):
    """Prepare, solve, replay and publish, with no reuse between consecutive requests."""
    ready = now()
    require(0 < start <= ready, "Invalid launch timestamp")
    records, grids = [], []
    donor = None
    for i, (origin, dx) in enumerate(scores.LAYOUT[name]):
        part = folder / str(i)
        west = ledger.replay(donor, origin) if i else None
        data = study(dx, origin, west)
        run, record = invoke(binary, part, data)
        history = load_bound(part, record, complete=False)
        if not i:
            donor = history
        record.update(history_sha256=history.sha256, steps=len(history.steps), decoded=now())
        grids.append(grid(run, data, ledger.volumes(history)))
        records.append(record)
    series = scores.outputs(name, grids)
    output_sha256 = write(folder / "outputs.json", series)
    end = now()
    require(end - start <= 300_000_000_000, "Request exceeded 300 s")
    write(folder / "receipt.json", dict(name=name, start=start, published=end,
                                        ready=ready, runs=records, output_sha256=output_sha256))


def rss(pid):
    """Sum current resident pages over this fresh process and all descendants."""
    root = Path("/proc") / str(pid)
    try:
        children = set()
        for task in (root / "task").iterdir():
            children.update((task / "children").read_text().split())
        pages = int((root / "statm").read_text().split()[1])
    except (ProcessLookupError, FileNotFoundError):
        return 0
    return pages * os.sysconf("SC_PAGE_SIZE") + sum(rss(child) for child in children)


def measure(binary, folder, name, core):
    folder.mkdir()
    command = ["taskset", "-c", str(core), sys.executable, "-B", __file__, binary, folder, name]
    peak = samples = 0
    start = now()
    command.append(str(start))
    limit = start + 305_000_000_000
    with subprocess.Popen(command, start_new_session=True) as process:
        try:
            while process.poll() is None:
                peak = max(peak, rss(process.pid))
                samples += 1
                if now() > limit:
                    raise TimeoutError("Request watchdog")
                time.sleep(.005)
        except BaseException:
            if process.poll() is None:
                os.killpg(process.pid, signal.SIGKILL)
            raise
        require(process.returncode == 0 and peak > 0, f"Invalid measurement in {folder}")
    row = read(folder / "receipt.json")
    require(row["name"] == name, "Mislabeled request")
    require(row["start"] == start and start <= row["ready"] <= row["runs"][0]["start"]
            and row["published"] - start <= 300_000_000_000, "Incomplete launch interval")
    row.update(sampled_peak_tree_rss_bytes=peak, rss_samples=samples)
    return row


def verify_request(folder, row, expected=None):
    """Post-run audit outside the clock. Bind each publication to actual archived fields and fluxes."""
    name = row["name"]
    proofs, numerical, traces, grids = [], [], [], []
    for i, (record, (origin, dx)) in enumerate(zip(row["runs"], scores.LAYOUT[name], strict=True)):
        part = folder / str(i)
        run = part / "store" / record["id"]
        require(digest(run / "manifest.json") == record["manifest_sha256"], "Changed manifest")
        require(digest(part / "study.json") == record["request_sha256"], "Changed input")
        tr = load_bound(part, record)
        require(record["history_sha256"] == tr.sha256 and record["steps"] == len(tr.steps),
                "Changed history")
        data = study(dx, origin, ledger.replay(traces[0], origin) if i else None)
        require(read(part / "study.json") == data, "Study differs from the frozen request")
        checked = verify(part, tr)
        audit = ledger.audit(tr)
        require(audit["eligible"], "Unexpected loss of outgoing margin")
        grids.append(grid(run, data, ledger.volumes(tr)))
        numerical.append(dict(study=record["request_sha256"], fields=checked))
        proofs.append(audit)
        traces.append(tr)
    if expected is not None:
        require(numerical == expected, "Different study, fields or diagnostics on repeat")
    output = read(folder / "outputs.json")
    require(digest(folder / "outputs.json") == row["output_sha256"]
            and scores.outputs(name, grids) == output, "Unbound publication")
    results = dict(archives=proofs)
    if len(traces) == 2:
        results["transfer"] = ledger.transfer(*traces, int(traces[1].x0))
    write(folder / "verification.json", results)
    row["verification_sha256"] = digest(folder / "verification.json")
    row["valid"] = True
    return numerical, output, results


if __name__ == "__main__":
    execute(Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3], int(sys.argv[4]))
