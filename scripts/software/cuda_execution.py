"""Run the opt-in D5 CLI and HTTP CUDA controls on the frozen R02-x case."""

import argparse
from contextlib import contextmanager
import hashlib
import json
import os
from pathlib import Path
import re
import shlex
import shutil
import subprocess
import sys
import tempfile
import time
import traceback
from urllib import error, request

sys.path.insert(0, str(Path(__file__).resolve().parent))
import cuda_archive as archive

agreement = archive.agreement
require = archive.require
KEY = "r02-x"
RUNS = "/api/v1/runs"
PRODUCT = ("hydroflow", "hydroflow-server", "hydroflow-runner")
COMPANION = "hydroflow-cuda-runner"
INVALID_CLI = "invalid arguments"
INVALID_HTTP = "use one query parameter: target=cpu or target=cuda"
REFUSALS = {
    "invalid": (["other"], INVALID_CLI, INVALID_HTTP),
    "repeated": (["cuda", "cpu"], INVALID_CLI, INVALID_HTTP),
    "hidden-device": (["cuda"], "CUDA_ERROR_NO_DEVICE", "CUDA_ERROR_NO_DEVICE"),
    "missing-compiler": (["cuda"], "Cannot load libnvrtc.so.12", "Cannot load libnvrtc.so.12"),
    "missing-companion": (["cuda"], "Install hydroflow-cuda-runner next to hydroflow-runner",
                          "Install hydroflow-cuda-runner next to hydroflow-runner"),
    "incompatible-companion": (["cuda"], "Install hydroflow-cuda-runner from the same build",
                               "Install hydroflow-cuda-runner from the same build"),
}


def study_for_r02(reference):
    path = reference / "inputs" / f"{KEY}.json"
    _, meta = archive.frozen_case(reference, KEY)
    require(agreement.digest(path) == meta["input_sha256"], "Frozen R02-x request digest differs")
    hydraulic = agreement.read(path)
    require(set(hydraulic) == {"schema_version", "nx", "ny", "dx", "dy", "gravity", "cfl", "dry_depth",
                               "bed", "h", "qx", "qy", "stop"}, "Unexpected frozen R02-x parameters")
    nx, ny = hydraulic["nx"], hydraulic["ny"]
    require((nx, ny) == (400, 4) and hydraulic["stop"] == {"time": 6.0}
            and meta["times"] == [0.0, 6.0], "Unexpected frozen R02-x shape or schedule")

    def north_first(field):
        data = hydraulic[field]
        require(len(data) == nx * ny, f"Unexpected R02-x length: {field}")
        return [value for row in reversed(range(ny)) for value in data[row * nx:(row + 1) * nx]]

    template = agreement.ROOT / "crates/hydroflow-model/examples/hydraulic.json"
    study = agreement.read(template)
    study["name"] = "D5 R02-x dry-bed release"
    study["domain"]["grid"].update(columns=nx, rows=ny, cell_width_m=hydraulic["dx"],
                                   cell_height_m=hydraulic["dy"])
    study["domain"]["terrain"]["elevation_m"] = north_first("bed")
    conditions = study["conditions"]
    conditions["initial"] = {name: north_first(field) for name, field in
                             (("depth_m", "h"), ("qx_m2_s", "qx"), ("qy_m2_s", "qy"))}
    conditions["duration_s"] = study["outputs"]["every_steps"] = int(hydraulic["stop"]["time"])
    for boundary in conditions["boundaries"]:
        boundary["end_index_exclusive"] = nx if boundary["edge"] in ("north", "south") else ny
    study["numerics"] = {name: hydraulic[name] for name in ("gravity", "cfl", "dry_depth")}
    study["numerics"]["threads"] = meta["workers"]
    return study, meta


def cli_command(bin_dir, folder, env, name, args):
    with (folder / f"{name}.stdout").open("xb") as stdout, (folder / f"{name}.stderr").open("xb") as stderr:
        code = subprocess.run([bin_dir / "hydroflow", "--root", folder / "store", *args],
                              stdout=stdout, stderr=stderr, env=env, timeout=60).returncode
    return code, (folder / f"{name}.stdout").read_bytes(), (folder / f"{name}.stderr").read_text()


@contextmanager
def http_server(bin_dir, folder, env):
    stdout_path = folder / "server.stdout"
    with stdout_path.open("xb") as stdout, (folder / "server.stderr").open("xb") as stderr:
        args = [bin_dir / "hydroflow-server", "--root", folder / "store", "--port", "0"]
        with subprocess.Popen(args, stdout=stdout, stderr=stderr, env=env) as server:
            try:
                deadline = time.monotonic() + 15
                while time.monotonic() < deadline and server.poll() is None:
                    line = stdout_path.read_text().split("\n", 1)
                    if len(line) > 1:
                        require(re.fullmatch(r"http://127\.0\.0\.1:[0-9]+", line[0]),
                                "Unexpected HTTP server address")
                        yield line[0]
                        return
                    time.sleep(0.05)
                raise ValueError("HTTP server did not start")
            finally:
                if server.poll() is None:
                    server.terminate()
                    try:
                        server.wait(timeout=5)
                    except subprocess.TimeoutExpired:
                        server.kill()
                        server.wait()


def http(base, path, body=None):
    data = None if body is None else json.dumps(body, allow_nan=False).encode()
    headers = {} if body is None else {"Content-Type": "application/json"}
    req = request.Request(base + path, data=data, headers=headers)
    opener = request.build_opener(request.ProxyHandler({}))
    try:
        response = opener.open(req, timeout=60)
    except error.HTTPError as failure:
        response = failure
    with response:
        return response.status, response.read()


def http_manifest(base, run_id, folder):
    require(archive.RUN_ID.fullmatch(run_id), "Invalid HTTP run ID")
    deadline = time.monotonic() + 60
    while time.monotonic() < deadline:
        status, data = http(base, f"{RUNS}/{run_id}")
        (folder / "inspect.json").write_bytes(data)
        require(status == 200, "HTTP inspection failed")
        manifest = json.loads(data)["manifest"]
        require(manifest["run_id"] == run_id, "HTTP inspection returned another run")
        if manifest["state"] not in ("queued", "running"):
            return manifest
        time.sleep(0.05)
    raise ValueError("HTTP run did not reach a terminal state")


def check_run(folder, manifest, study, target, reference, result, base=None):
    run_id = manifest["run_id"]
    require(archive.RUN_ID.fullmatch(run_id), "Invalid completed run ID")
    run = folder / "store" / run_id
    result["state"] = manifest["state"]
    metadata, paths = archive.check_archive(run, manifest, study, target)
    result.update(executed_target=target, engine=manifest["engine"],
                  resolved_study_sha256=manifest["resolved_study_sha256"])
    values = archive.read_frames(run, paths, metadata)
    if base:
        chunks = {path for field in paths.values() for path in field}
        for entry in manifest["artefacts"]:
            if entry["path"] in chunks:
                status, data = http(base, f"{RUNS}/{run_id}/fields/{entry['sha256']}")
                require(status == 200 and hashlib.sha256(data).hexdigest() == entry["sha256"],
                        f"HTTP field differs from verified archive: {entry['path']}")
        result["http_chunks_verified"] = len(chunks)
    result["archive"] = {
        "field_bytes": manifest["resources"]["field_bytes"],
        "artefacts": len(manifest["artefacts"]),
        "times_s": metadata["times"],
        "accepted_steps": metadata["steps"],
        "warnings": manifest["warnings"],
    }
    result["agreement"] = archive.compare_case(KEY, reference, values, metadata)
    require(result["agreement"]["passed"], "Frozen R02-x agreement failed")
    return metadata, values


def run_cli(bin_dir, folder, env, source, study, selector, reference, result):
    cli_target = [] if selector is None else ["--target", selector]
    code, stdout, _ = cli_command(bin_dir, folder, env, "run", ["run", source, *cli_target])
    result["exit_code"] = code
    require(code == 0, "CLI run did not complete successfully")
    manifest = json.loads(stdout)
    code, stdout, _ = cli_command(bin_dir, folder, env, "inspect", ["inspect", manifest["run_id"]])
    require(code == 0 and json.loads(stdout) == manifest, "CLI inspection differs from launch output")
    return check_run(folder, manifest, study, selector or "cpu", reference, result)


def run_http(bin_dir, folder, env, study, selector, reference, result):
    with http_server(bin_dir, folder, env) as base:
        query = "" if selector is None else f"?target={selector}"
        status, data = http(base, RUNS + query, study)
        (folder / "launch.json").write_bytes(data)
        result["http_status"] = status
        require(status == 202, "HTTP run was not accepted")
        manifest = http_manifest(base, json.loads(data)["run_id"], folder)
        return check_run(folder, manifest, study, selector or "cpu", reference, result, base)


def store_empty(folder, listed, result):
    entries = sum(1 for _ in (folder / "store").glob("run-*"))
    result.update(listed_runs=len(listed), stored_runs=entries)
    require(not listed and entries == 0, "A rejected target created a run")


def refuse_cli(bin_dir, folder, env, source, case, result):
    targets, fragment, _ = REFUSALS[case]
    args = ["run", source]
    for target in targets:
        args.extend(("--target", target))
    code, stdout, stderr = cli_command(bin_dir, folder, env, "run", args)
    result["exit_code"] = code
    if case == "missing-compiler" and code == 0:
        result["status"] = "inconclusive"
        result["reason"] = "CUDA ran without the compiler override"
        return
    code_list, listed, _ = cli_command(bin_dir, folder, env, "list", ["list"])
    require(code_list == 0, "CLI run listing failed")
    store_empty(folder, json.loads(listed), result)
    expected_code = 2 if fragment == INVALID_CLI else 1
    require(code == expected_code and not stdout and fragment in stderr,
            "CLI refusal differs from expected target error")
    result["diagnostic_fragment"] = fragment


def refuse_http(bin_dir, folder, env, study, case, result):
    targets, _, fragment = REFUSALS[case]
    with http_server(bin_dir, folder, env) as base:
        path = RUNS + "?" + "&".join(f"target={target}" for target in targets)
        status, data = http(base, path, study)
        (folder / "launch.json").write_bytes(data)
        result["http_status"] = status
        if case == "missing-compiler" and status == 202:
            manifest = http_manifest(base, json.loads(data)["run_id"], folder)
            require(manifest["state"] == "completed",
                    "CUDA ran but failed after queueing without the compiler")
            result["status"] = "inconclusive"
            result["reason"] = "CUDA ran without the compiler override"
            return
        list_status, listed = http(base, RUNS + "/list", {})
        (folder / "list.json").write_bytes(listed)
        require(list_status == 200, "HTTP run listing failed")
        store_empty(folder, json.loads(listed)["runs"], result)
        require(status == 400 and fragment in json.loads(data)["message"],
                "HTTP refusal differs from expected target error")
        result["diagnostic_fragment"] = fragment


@contextmanager
def case_report(output, cases, name):
    folder = output / name
    folder.mkdir()
    result = {"status": "pass"}
    cases[name] = result
    try:
        yield folder, result
    except (OSError, ValueError, KeyError, TypeError, IndexError, ArithmeticError,
            subprocess.SubprocessError) as exc:
        result.update(status="fail", error=type(exc).__name__)
        (folder / "error.log").write_text(traceback.format_exc())
        print(f"{name} failed, see its error.log", file=sys.stderr)


def isolated_bin_dir(bin_dir, directory):
    for name in PRODUCT:
        try:
            os.link(bin_dir / name, directory / name)
        except OSError:
            shutil.copy2(bin_dir / name, directory / name)


def incompatible_companion(path, engine):
    wrong_commit = "1" * 40 if engine["commit"] == "0" * 40 else "0" * 40
    reply = shlex.quote(json.dumps({**engine, "commit": wrong_commit}))
    path.write_text(f"#!/bin/sh\n[ \"$1\" = --probe ] || exit 99\nprintf '%s\\n' {reply}\n")
    path.chmod(0o700)


def run_refusals(bin_dir, output, cases, env, source, study):
    hidden = {**env, "CUDA_VISIBLE_DEVICES": ""}
    without_nvrtc = {k: v for k, v in env.items() if k not in ("HYDROFLOW_NVRTC_DIR", "LD_LIBRARY_PATH")}

    def both(case, executable_dir, environment):
        with case_report(output, cases, f"cli-{case}") as (folder, result):
            refuse_cli(executable_dir, folder, environment, source, case, result)
        with case_report(output, cases, f"http-{case}") as (folder, result):
            refuse_http(executable_dir, folder, environment, study, case, result)

    both("invalid", bin_dir, env)
    both("repeated", bin_dir, env)
    both("hidden-device", bin_dir, hidden)
    both("missing-compiler", bin_dir, without_nvrtc)
    with tempfile.TemporaryDirectory(prefix="isolated-bin-", dir=output) as temp:
        isolated = Path(temp)
        isolated_bin_dir(bin_dir, isolated)
        both("missing-companion", isolated, env)
        engine = cases["cli-cuda"].get("engine") or cases["http-cuda"].get("engine")
        if engine is None:
            for surface in ("cli", "http"):
                cases[f"{surface}-incompatible-companion"] = {
                    "status": "inconclusive", "reason": "No CUDA engine receipt to alter"}
        else:
            incompatible_companion(isolated / COMPANION, engine)
            both("incompatible-companion", isolated, env)


def verify(args, report):
    env = {**os.environ, "HYDROFLOW_LOT": "gpu-execution"}
    names = (*PRODUCT, COMPANION)
    require(all((args.bin_dir / name).is_file() and os.access(args.bin_dir / name, os.X_OK)
                for name in names), "The full release directory must contain all four executable files")
    report["binaries_sha256"] = {name: agreement.digest(args.bin_dir / name) for name in names}
    study, original = study_for_r02(args.reference)
    source = args.output / f"{KEY}.json"
    agreement.write(source, study)
    report["reference"] = {
        "case": KEY,
        "manifest_sha256": agreement.digest(args.reference / "manifest.json"),
        "input_sha256": original["input_sha256"],
        "fields_sha256": original["fields_sha256"],
        "request_sha256": agreement.digest(source),
    }
    cases = report["cases"]
    perturbation_input = None
    for selector in (None, "cpu", "cuda"):
        label = selector or "default"
        with case_report(args.output, cases, f"cli-{label}") as (folder, result):
            result["requested_target"] = selector
            candidate = run_cli(args.bin_dir, folder, env, source, study, selector, args.reference, result)
            if selector == "cpu":
                perturbation_input = candidate
        with case_report(args.output, cases, f"http-{label}") as (folder, result):
            result["requested_target"] = selector
            run_http(args.bin_dir, folder, env, study, selector, args.reference, result)

    with case_report(args.output, cases, "same-study") as (_, result):
        targets = ("default", "cpu", "cuda")
        names = [f"{surface}-{target}" for surface in ("cli", "http") for target in targets]
        digests = {name: cases[name].get("resolved_study_sha256") for name in names}
        result["resolved_study_sha256"] = digests
        require(None not in digests.values() and len(set(digests.values())) == 1,
                "Resolved input digests do not match across interfaces and targets")
        for selector in targets:
            require(cases[f"cli-{selector}"]["engine"] == cases[f"http-{selector}"]["engine"],
                    "Engine identity differs across product interfaces")
        require(cases["cli-default"]["engine"] == cases["cli-cpu"]["engine"],
                "Explicit CPU and default execution identities differ")

    with case_report(args.output, cases, "discharge-perturbation") as (_, result):
        require(perturbation_input is not None, "A passing CLI CPU archive is required for the control")
        metadata, values = perturbation_input
        values[-1, 1] *= -1
        result["change"] = "Reversed eastward unit discharge in the final frame"
        result["agreement"] = archive.compare_case(KEY, args.reference, values, metadata)
        score = result["agreement"]
        require(not score["passed"] and not score["gates"]["qx_maximum"],
                "Comparator accepted a deliberate discharge reversal")

    run_refusals(args.bin_dir, args.output, cases, env, source, study)
    require(report["binaries_sha256"] == {name: agreement.digest(args.bin_dir / name) for name in names},
            "Release executable digest changed during the controls")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("bin-dir", "reference", "output"):
        parser.add_argument("--" + name, type=lambda value: Path(value).resolve(), required=True)
    args = parser.parse_args()
    args.output.mkdir()
    report = {"schema_version": 1, "status": "fail", "cases": {}}
    try:
        verify(args, report)
        states = {item["status"] for item in report["cases"].values()}
        if "fail" not in states:
            report["status"] = "inconclusive" if "inconclusive" in states else "pass"
    except (OSError, ValueError, KeyError, TypeError, IndexError, ArithmeticError,
            subprocess.SubprocessError) as exc:
        report["error"] = type(exc).__name__
        (args.output / "execution-error.log").write_text(traceback.format_exc())
        print("CUDA execution controls could not finish, see execution-error.log", file=sys.stderr)
    finally:
        agreement.write(args.output / "report.json", report)
    return 0 if report["status"] == "pass" else 1


if __name__ == "__main__":
    sys.exit(main())
