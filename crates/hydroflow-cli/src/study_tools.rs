use std::{
    ffi::{OsStr, OsString},
    fs::{self, File},
    io::{Write, stderr, stdout},
    path::Path,
    process,
};

use hydroflow_app::{
    Application, Error, LaunchPolicy, baseless_estimate, decode_json, duplicate_variant, estimate,
    export::{ExportInput, ExportKind, result_quality},
    model::{contract::Label, manifest::RunManifest, study::Study},
    operations::Operation,
    summary::SummaryInput,
    with_ground,
};
use serde_json::{Value, json};

use super::{
    CONFLICT, FAILURE, Failure, INVALID_STUDY, Result, USAGE_ERROR, run_id, screen, study,
};

pub fn estimate_file(file: &Path) -> Result<u8> {
    let study = study(file)?;
    let result = estimate(&study).map_err(invalid_study)?;
    let notes = result.notes.iter().map(String::as_str);
    screen::warn(notes.chain(baseless_estimate(&study)));
    super::json(&result)
}

/// Same operations and refusals as HTTP and MCP.
pub fn draft(root: &Path, args: &[OsString]) -> Result<u8> {
    let text = |value: &OsString| value.to_str().map(String::from).ok_or_else(Failure::usage);
    let version = |value| text(value)?.parse::<u32>().map_err(|_| Failure::usage());
    let answers = |file| decode_json::<Value>(&fs::read(file)?).map_err(Failure::from);
    let [action, args @ ..] = args else {
        return Err(Failure::usage());
    };
    let (operation, input) = match (action.to_str(), args) {
        (Some("create"), []) => (Operation::DraftCreate, json!({})),
        (Some("create"), [file]) => (Operation::DraftCreate, json!({"answers": answers(file)?})),
        (Some("read"), [id]) => (Operation::DraftRead, json!({"draft_id": text(id)?})),
        (Some("answer"), [id, read, file]) => (
            Operation::DraftAnswer,
            json!({"draft_id": text(id)?, "version": version(read)?, "answers": answers(file)?}),
        ),
        (Some("finish"), [id, read]) => (
            Operation::DraftFinish,
            json!({"draft_id": text(id)?, "version": version(read)?}),
        ),
        _ => return Err(Failure::usage()),
    };
    let input = serde_json::to_vec(&input).map_err(|error| Failure::new(FAILURE, error))?;
    let result = operation.invoke(&Application::local(root)?, &input, LaunchPolicy::Fresh);
    super::json(&result.map_err(invalid_study)?)
}

pub fn summary(root: &Path, ids: &[OsString]) -> Result<u8> {
    let input = SummaryInput {
        run_ids: ids.iter().map(|id| run_id(id)).collect::<Result<_>>()?,
    };
    input
        .validate()
        .map_err(|error| Failure::new(USAGE_ERROR, error))?;
    let bytes = Application::local(root)?
        .study_summary(&input)?
        .to_bytes()?;
    let mut output = stdout().lock();
    output.write_all(&bytes)?;
    output.flush()?;
    Ok(0)
}

pub fn variant_file(file: &Path, name: &OsStr, output: &Path) -> Result<u8> {
    let name = Label::new(name.to_str().ok_or_else(Failure::usage)?)
        .map_err(|error| invalid_study(error.into()))?;
    let variant = duplicate_variant(&study(file)?, &name).map_err(invalid_study)?;
    publish(&variant, output)?;
    super::json(&variant)
}

/// Write the study again with the ground of its fine zones, and print how they fit the grid.
pub fn zone_ground(file: &Path, source: &OsStr, options: &OsStr, output: &Path) -> Result<u8> {
    let refined =
        with_ground(&study(file)?, Path::new(source), Path::new(options)).map_err(invalid_study)?;
    publish(&refined, output)?;
    let (_, report) = (refined.refined_study()).map_err(|error| invalid_study(error.into()))?;
    super::json(&report)
}

fn publish(study: &Study, output: &Path) -> Result<()> {
    let mut bytes =
        serde_json::to_vec_pretty(study).map_err(|error| Failure::new(FAILURE, error))?;
    bytes.push(b'\n');

    // Publish the completed study through an exclusive link.
    let parent = output.parent().ok_or_else(Failure::usage)?;
    let staging = parent.join(format!(".hydroflow-variant-{}.tmp", process::id()));
    let mut file = File::create_new(&staging)?;
    let result = file
        .write_all(&bytes)
        .and_then(|()| file.sync_all())
        .and_then(|()| fs::hard_link(&staging, output));
    drop(file);
    let _ = fs::remove_file(staging);
    result.map_err(|error| {
        if error.kind() == std::io::ErrorKind::AlreadyExists {
            Failure::new(
                CONFLICT,
                format!("output already exists: {}", output.display()),
            )
        } else {
            error.into()
        }
    })
}

pub fn export_file(root: &Path, kind: &OsStr, id: &OsStr, output: &Path) -> Result<u8> {
    let kind = match kind.to_str() {
        Some("series") => ExportKind::Series,
        Some("fields") => ExportKind::Fields,
        Some("study") => ExportKind::Study,
        _ => return Err(Failure::usage()),
    };
    let app = Application::local(root)?;
    let artifact = app.export(&ExportInput {
        run_id: run_id(id)?,
        kind,
    })?;
    app.copy_export(&artifact, output)?;
    super::json(&artifact)
}

pub fn report_quality(manifest: &RunManifest) {
    let _ = writeln!(
        stderr().lock(),
        "result_quality={} run_id={}",
        result_quality(manifest).as_str(),
        manifest.run_id.as_str(),
    );
}

fn invalid_study(error: Error) -> Failure {
    match error {
        Error::Invalid(_) => Failure::new(INVALID_STUDY, error),
        _ => error.into(),
    }
}
