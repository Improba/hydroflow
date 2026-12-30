"""Exact-anchor patch for the disposable D1 trace build."""

import difflib
from pathlib import Path
import subprocess


SNIPPETS = Path(__file__).parent
LOCKED = "e29862ff881845580ba32d213de70f2749bd61df"
ENGINE = "crates/hydroflow-engine/src/solver2d/"
WORKER = "crates/hydroflow-app/src/worker/hydraulic.rs"
RUNNER = "crates/hydroflow-app/src/launch/runner.rs"


def git(clone, *args, **kwargs):
    return subprocess.check_output(["git", "-C", str(clone), *args], **kwargs)


def snippet(name):
    return (SNIPPETS / name).read_text(encoding="utf-8")


def replace(text, old, new):
    if text.count(old) != 1:
        raise ValueError(f"D1 trace patch anchor did not match uniquely: {old!r}")
    return text.replace(old, new)


def evolve(text):
    text = replace(text, "mod workers;", "mod workers;\npub mod zoom_trace;")
    text = replace(
        text,
        "    let mut next = state.clone();",
        """    let mut next = state.clone();
    let mut audit = zoom_trace::Session::start(
        &grid, pool.is_some() || restart.is_some() || manning.is_some(),
    )?;""",
    )
    text = replace(text, "            if limit.is_some() {",
                   "            let mut guard = None;\n            if limit.is_some() {")
    text = replace(
        text,
        "                if let Some(axis) = fallback",
        """                if audit.is_some() {
                    let (room, cell) = step::zoom_headroom(&grid, &state, &x, &y, dt);
                    guard = Some((room, cell, grid.repeated));
                }
                if let Some(axis) = fallback""",
    )
    text = replace(
        text,
        "                std::mem::swap(&mut state, &mut next);",
        """            }
            if let Some(audit) = &mut audit {
                audit.accepted(index, [time, end, dt], &grid, &state, &x, &y, &open, guard)?;
            }
            if limit.is_some() {
                std::mem::swap(&mut state, &mut next);""",
    )
    text = replace(
        text,
        """        time = match pool {
            Some(pool) => pool.install(update)?,
            None => update()?,
        };""",
        """        let outcome = match pool {
            Some(pool) => pool.install(update),
            None => update(),
        };
        time = match outcome {
            Ok(end) => end,
            Err(error) => {
                if let Some(audit) = &mut audit {
                    audit.finish(index - 1, time, &grid, &state, study, &mut open, Some(&error))?;
                }
                return Err(error);
            }
        };""",
    )
    text = replace(
        text,
        """        if !observer(index, time, &state.h, &state.qx, &state.qy, open.balance)? {
            return Ok(open.balance);
        }
        let done""",
        """        let observing = observer(index, time, &state.h, &state.qx, &state.qy, open.balance)?;
        let done""",
    )
    return replace(
        text,
        """        if done {
            return Ok(open.balance);
        }
    }
    Err(format!(
        "stop time not reached after {MAX_STEPS} steps at t={time}"
    ))""",
        """        if done || !observing || index == MAX_STEPS {
            let failure = if done {
                None
            } else if !observing {
                Some("observer stopped early".into())
            } else {
                Some(format!("stop time not reached after {MAX_STEPS} steps at t={time}"))
            };
            if let Some(audit) = &mut audit {
                audit.finish(index, time, &grid, &state, study, &mut open, failure.as_deref())?;
            }
            if observing && let Some(error) = failure {
                return Err(error);
            }
            return Ok(open.balance);
        }
    }
    Err(format!(
        "stop time not reached after {MAX_STEPS} steps at t={time}"
    ))""",
    )


def boundary(text):
    text = replace(text, "    free: bool,", "    free: bool,\n    zoom_trace: Option<[Real; 3]>,")
    text = replace(text, "                    free,",
                   "                    free,\n                    zoom_trace: None,")
    text = replace(text, "            free: true,", "            free: true,\n            zoom_trace: None,")
    text = replace(text, "    pub balance: BoundaryBalance,",
                   "    pub balance: BoundaryBalance,\n    zoom_refusal: Option<(Side, usize, Cell)>,")
    text = replace(text, "    /// State cells used by each open face", snippet("open.rs")
                   + "\n    /// State cells used by each open face")
    text = replace(text, "        for (slot, face) in self.faces.iter_mut().enumerate() {",
                   """        let zoom_refusal = &mut self.zoom_refusal;
        *zoom_refusal = None;
        for (slot, face) in self.faces.iter_mut().enumerate() {""")
    text = replace(text, "            let error = |why: String| {",
                   """            let mut error = |why: String| {
                *zoom_refusal = Some((side, i, cell));""")
    text = replace(text, "                face.outward_flux = sign * 0.0;",
                   "                face.zoom_trace = Some([0.0; 3]);\n"
                   "                face.outward_flux = sign * 0.0;")
    text = replace(text, "let trace = Trace::new(study, i, cell, axis, sign, data).map_err(error)?;",
                   "let trace = Trace::new(study, i, cell, axis, sign, data).map_err(&mut error)?;")
    text = replace(text, "let flow = trace.flux(sign, study.gravity, cell.h, s).map_err(error)?;",
                   """let flow = trace.flux(sign, study.gravity, cell.h, s).map_err(&mut error)?;
            face.zoom_trace = Some(zoom_global(axis, sign, &trace));""")
    return replace(text,
                   "#[cfg(test)]",
                   """fn zoom_global(axis: Axis, sign: Real, trace: &Trace) -> [Real; 3] {
    match axis {
        Axis::X => [trace.h, sign * trace.un, trace.ut],
        Axis::Y => [trace.h, trace.ut, sign * trace.un],
    }
}

#[cfg(test)]""")


def worker(text):
    return replace(text,
                   "        let expected = self.manifest.engine.clone();",
                   """        let _zoom = if backend.is_none() {
            if let Some(path) = std::env::var_os("HYDROFLOW_ZOOM_TRACE") {
                let (east, north) = study.domain.grid.storage_axes()?;
                let south = north.edge(0).min(north.edge(north.cell_count()));
                Some(hydroflow_engine::solver2d::zoom_trace::configure(
                    Path::new(&path),
                    self.manifest.run_id.as_str(),
                    self.manifest.resolved_study_sha256.as_str(),
                    [east.edge(0), south],
                ).map_err(Error::invalid)?)
            } else {
                None
            }
        } else {
            None
        };
        let expected = self.manifest.engine.clone();""")


def patch_bytes(clone):
    """Return the deterministic diff against the locked revision."""
    edits = {
        ENGINE + "mod.rs": evolve,
        ENGINE + "step.rs": lambda old: old + snippet("guard.rs"),
        ENGINE + "sweep.rs": lambda old: replace(
            old, "    pub fn store", snippet("sweep.rs") + "\n    pub fn store"
        ),
        ENGINE + "boundary/mod.rs": boundary,
        ENGINE + "zoom_trace.rs": lambda _: snippet("trace.rs"),
        WORKER: worker,
        RUNNER: lambda old: replace(
            old,
            "        command.env_clear().stdin(Stdio::null());",
            """        command.env_clear().stdin(Stdio::null());
        if let Some(path) = env::var_os("HYDROFLOW_ZOOM_TRACE") {
            command.env("HYDROFLOW_ZOOM_TRACE", path);
        }""",
        ),
    }
    parts = []
    for path, edit in edits.items():
        new = path.endswith("/zoom_trace.rs")
        old = "" if new else git(clone, "show", f"{LOCKED}:{path}").decode("utf-8")
        parts.extend(difflib.unified_diff(
            old.splitlines(keepends=True),
            edit(old).splitlines(keepends=True),
            fromfile="/dev/null" if new else f"a/{path}",
            tofile=f"b/{path}",
        ))
    return "".join(parts).encode("utf-8")


def instrument(clone):
    """Verify the clean disposable checkout and install the patch."""
    clone = Path(clone).resolve()
    root = Path(__file__).resolve().parents[3]
    if clone == root or Path(git(clone, "rev-parse", "--show-toplevel").decode().strip()) != clone:
        raise ValueError("the trace target must be a separate checkout root")
    if git(clone, "rev-parse", "HEAD").decode().strip() != LOCKED:
        raise ValueError(f"the trace requires D1 at {LOCKED}")
    if git(clone, "status", "--porcelain"):
        raise ValueError("the disposable D1 checkout must be clean")
    patch = patch_bytes(clone)
    git(clone, "apply", "--check", input=patch)
    git(clone, "apply", input=patch)
    return patch
