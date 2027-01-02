use std::{
    env,
    ffi::{OsStr, OsString},
    fs,
    io::{self, Write},
    path::Path,
    process::ExitCode,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use hydroflow_app::{
    Application, DAMAGED_RUN, Error, LaunchPolicy, Target,
    evidence::{DocumentInput, available_models},
    model::{
        manifest::{RunId, RunState, Sha256},
        study::{Model, Study},
    },
    model_label, validate_study, verify_2d_with_threads,
};
use serde::Serialize;
use signal_hook::{
    consts::{SIGINT, SIGTERM},
    flag,
};

mod campaign;
mod place;
mod screen;
mod study_tools;
mod terrain;

use study_tools::estimated;

const USAGE: &str = "Usage:
  hydroflow capabilities
  hydroflow models
  hydroflow document sheet [first_order|second_order|staggered]
  hydroflow document limits|matrix|report
  hydroflow validate FILE
  hydroflow estimate FILE
  hydroflow variant FILE NAME OUTPUT_FILE
  hydroflow zone-ground FILE ELEVATION_TIF OPTIONS_JSON OUTPUT_FILE
  hydroflow verify-2d-final STUDY_JSON OUTPUT_DIR
  hydroflow verify-2d STUDY_JSON OUTPUT_DIR [--threads COUNT]
  hydroflow --root PATH run FILE [--target cpu|cuda] (default: cpu)
  hydroflow --root PATH validate|estimate|run --study SHA256 [--target cpu|cuda]
  hydroflow --root PATH campaign run FILE
  hydroflow campaign slurm prepare CAMPAIGN_FILE BATCH_DIR
  hydroflow campaign slurm verify BATCH_DIR
  hydroflow campaign slurm submit BATCH_DIR [--hold]
  hydroflow campaign slurm status BATCH_DIR
  hydroflow campaign slurm cancel BATCH_DIR
  hydroflow campaign slurm collect BATCH_DIR DESTINATION
  hydroflow campaign slurm task BATCH_DIR INDEX
  hydroflow --root PATH resume ID
  hydroflow --root PATH inspect ID
  hydroflow --root PATH compare LEFT_ID RIGHT_ID
  hydroflow --root PATH study-summary RUN_ID [RUN_ID ...]
  hydroflow --root PATH at ID EASTING NORTHING|PROBE
  hydroflow --root PATH export series|fields|study ID OUTPUT_FILE
  hydroflow --root PATH export hazard ID OUTPUT_DIR
  hydroflow --root PATH export refined ID OUTPUT_FILE
  hydroflow --root PATH list
  hydroflow --root PATH events ID
  hydroflow --root PATH cancel ID
  hydroflow --root PATH import-terrain FILE OPTIONS_JSON
  hydroflow --root PATH draft create [ANSWERS_JSON]
  hydroflow --root PATH draft read ID
  hydroflow --root PATH draft answer ID VERSION ANSWERS_JSON
  hydroflow --root PATH draft finish ID VERSION
  hydroflow fetch-terrain CACHE MIN_E MIN_N MAX_E MAX_N CELL_SIZE_M [--allow-network] [--bed-assumption TEXT]
  hydroflow --help
";

const FAILURE: u8 = 1;
const USAGE_ERROR: u8 = 2;
const INVALID_STUDY: u8 = 3;
const NOT_FOUND: u8 = 4;
const CONFLICT: u8 = 5;
const CANCELLED: u8 = 6;
const INTERRUPTED: u8 = 130;

struct Failure {
    code: u8,
    message: String,
}

impl Failure {
    fn new(code: u8, error: impl std::fmt::Display) -> Self {
        Self {
            code,
            message: error.to_string(),
        }
    }

    fn usage() -> Self {
        Self::new(USAGE_ERROR, "invalid arguments")
    }
}

impl From<Error> for Failure {
    fn from(error: Error) -> Self {
        let code = match error {
            Error::NotFound(_) => NOT_FOUND,
            Error::Conflict(_) => CONFLICT,
            Error::Storage(why) => return Self::new(FAILURE, format!("{DAMAGED_RUN} ({why})")),
            _ => FAILURE,
        };
        Self::new(code, error)
    }
}

impl From<io::Error> for Failure {
    fn from(error: io::Error) -> Self {
        Self::new(FAILURE, error)
    }
}

type Result<T> = std::result::Result<T, Failure>;

fn main() -> ExitCode {
    let args: Vec<OsString> = env::args_os().skip(1).collect();
    ExitCode::from(match dispatch(&args) {
        Ok(code) => code,
        Err(error) => {
            let mut stderr = io::stderr().lock();
            let _ = writeln!(stderr, "hydroflow: {}", error.message);
            if error.code == USAGE_ERROR {
                let _ = stderr.write_all(USAGE.as_bytes());
            }
            error.code
        }
    })
}

fn dispatch(args: &[OsString]) -> Result<u8> {
    match args {
        [help] if help == "--help" || help == "-h" => {
            io::stderr().write_all(USAGE.as_bytes())?;
            Ok(0)
        }
        [command] if command == "capabilities" => {
            json(&serde_json::json!({"capabilities": hydroflow_app::CAPABILITIES}))
        }
        [command] if command == "models" => json(&available_models()),
        [command, name, scheme @ ..] if command == "document" && scheme.len() < 2 => {
            let mut input = serde_json::json!({"document": name.to_str()});
            if let [scheme] = scheme {
                input["scheme"] = scheme.to_str().into();
            }
            let input: DocumentInput =
                serde_json::from_value(input).map_err(|_| Failure::usage())?;
            json(&input.read().map_err(|_| Failure::usage())?)
        }
        [command, file] if command == "validate" => validate(file, &study(Path::new(file))?),
        [command, file] if command == "estimate" => estimated(&study(Path::new(file))?),
        [command, file, name, output] if command == "variant" => {
            study_tools::variant_file(Path::new(file), name, Path::new(output))
        }
        [command, file, source, options, output] if command == "zone-ground" => {
            study_tools::zone_ground(Path::new(file), source, options, Path::new(output))
        }
        [command, file, output, options @ ..]
            if command == "verify-2d" || (command == "verify-2d-final" && options.is_empty()) =>
        {
            let threads = match options {
                [] => None,
                [flag, count] if flag == "--threads" => {
                    let token = count
                        .to_str()
                        .filter(|s| s.bytes().all(|c| c.is_ascii_digit()))
                        .ok_or_else(Failure::usage)?;
                    Some(token.parse::<usize>().map_err(|_| Failure::usage())?)
                }
                _ => return Err(Failure::usage()),
            };
            let (file, output) = (Path::new(file), Path::new(output));
            let summary = if command == "verify-2d-final" {
                hydroflow_app::verify_2d_final(file, output)
            } else {
                verify_2d_with_threads(file, output, threads)
            }
            .map_err(|error| {
                let code = match error {
                    Error::Invalid(_) => INVALID_STUDY,
                    _ => FAILURE,
                };
                Failure::new(
                    code,
                    format!("{} to {}: {error}", file.display(), output.display()),
                )
            })?;
            json(&summary)
        }
        [command, backend, args @ ..] if command == "campaign" && backend == "slurm" => {
            campaign::slurm::dispatch(args)
        }
        [command, args @ ..] if command == "fetch-terrain" => terrain::fetch(args),
        [option, root, command, args @ ..] if option == "--root" => {
            in_root(Path::new(root), command, args)
        }
        _ => Err(Failure::usage()),
    }
}

fn in_root(root: &Path, command: &OsStr, args: &[OsString]) -> Result<u8> {
    match (command.to_str(), args) {
        (Some("validate"), [flag, id]) if flag == "--study" => validate(id, &saved(root, id)?),
        (Some("estimate"), [flag, id]) if flag == "--study" => estimated(&saved(root, id)?),
        (Some("run"), [file, options @ ..]) if file != "--target" => {
            let (id, options) = match options {
                [id, options @ ..] if file == "--study" => (Some(id), options),
                _ => (None, options),
            };
            let target = match options {
                [] => Target::Cpu,
                [flag, target] if flag == "--target" => match target.to_str() {
                    Some("cpu") => Target::Cpu,
                    Some("cuda") => Target::Cuda,
                    _ => return Err(Failure::usage()),
                },
                _ => return Err(Failure::usage()),
            };
            let study = id.map_or_else(|| study(Path::new(file)), |id| saved(root, id))?;
            let said = screen::before_run(&study)?;
            run_with(Application::local(root)?, study.model, &said, |app| {
                app.launch_on(&study, LaunchPolicy::Fresh, target)
            })
        }
        (Some("campaign"), args) => campaign::dispatch(root, args),
        (Some("resume"), [id]) => {
            let id = run_id(id)?;
            run_with(Application::local(root)?, Model::Swe2d, &[], |app| {
                app.resume(&id)
            })
        }
        (Some("inspect"), [id]) => {
            let id = run_id(id)?;
            let manifest = Application::local(root)?.inspect(&id)?;
            study_tools::report_quality(&manifest);
            json(&manifest)
        }
        (Some("compare"), [left, right]) => {
            let (left, right) = (run_id(left)?, run_id(right)?);
            let report = Application::local(root)?
                .compare(&left, &right)
                .map_err(|error| match error {
                    Error::Invalid(_) => Failure::new(CONFLICT, error),
                    _ => error.into(),
                })?;
            json(&report)
        }
        (Some("study-summary"), ids) => study_tools::summary(root, ids),
        (Some("at"), [id, place @ ..]) => place::read(root, &run_id(id)?, place),
        (Some("export"), [kind, id, output]) if kind == "hazard" => {
            json(&Application::local(root)?.export_hazard(&run_id(id)?, Path::new(output))?)
        }
        (Some("export"), [kind, id, output]) if kind == "refined" => {
            json(&Application::local(root)?.export_fine_cells(&run_id(id)?, Path::new(output))?)
        }
        (Some("export"), [kind, id, output]) => {
            study_tools::export_file(root, kind, id, Path::new(output))
        }
        (Some("list"), []) => {
            let listing = Application::local(root)?.list()?;
            for manifest in &listing.runs {
                study_tools::report_quality(manifest);
            }
            for id in &listing.damaged {
                let _ = writeln!(io::stderr().lock(), "damaged_run_id={}", id.as_str());
            }
            json(&listing.runs)
        }
        (Some("events"), [id]) => {
            let id = run_id(id)?;
            let app = Application::local(root)?;
            let events = app.events(&id)?;
            study_tools::report_quality(&app.inspect(&id)?);
            json(&events)
        }
        (Some("cancel"), [id]) => {
            let id = run_id(id)?;
            Application::local(root)?.cancel(&id)?;
            json(&serde_json::json!({ "run_id": id, "cancel_requested": true }))
        }
        (Some("draft"), args) => study_tools::draft(root, args),
        (Some("import-terrain"), [source, options]) => json(
            &Application::local(root)?
                .import_terrain_file(Path::new(source), Path::new(options))?,
        ),
        _ => Err(Failure::usage()),
    }
}

fn run_id(value: &OsStr) -> Result<RunId> {
    let text = value
        .to_str()
        .ok_or_else(|| Failure::new(USAGE_ERROR, "run ID must be UTF-8"))?;
    RunId::new(text).map_err(|error| Failure::new(USAGE_ERROR, error))
}

fn study(path: &Path) -> Result<Study> {
    let bytes = fs::read(path)
        .map_err(|error| Failure::new(FAILURE, format!("read {}: {error}", path.display())))?;
    validate_study(&bytes)
        .map_err(|error| Failure::new(INVALID_STUDY, format!("{}: {error}", path.display())))
}

/// Read a study finished from a draft or saved in Studio.
fn saved(root: &Path, id: &OsStr) -> Result<Study> {
    let id = Sha256::new(&id.to_string_lossy()).map_err(|why| Failure::new(USAGE_ERROR, why))?;
    Ok(Application::local(root)?.saved_study(&id)?)
}

fn validate(name: &OsStr, study: &Study) -> Result<u8> {
    let notes = hydroflow_app::study_notes(study)?;
    screen::say(&format!("{}: the study is valid.", name.display()));
    screen::warn(notes.iter().map(String::as_str));
    json(study)
}

/// Follow a run to its end. The warnings already `said` are not shown again.
fn run_with(
    app: Application,
    model: Model,
    said: &[String],
    launch: impl FnOnce(&Application) -> hydroflow_app::Result<RunId>,
) -> Result<u8> {
    let interrupted = Arc::new(AtomicBool::new(false));
    for signal in [SIGINT, SIGTERM] {
        flag::register(signal, Arc::clone(&interrupted))?;
    }
    let id = launch(&app)?;
    let label = model_label(model);
    {
        let mut stderr = io::stderr().lock();
        let _ = writeln!(stderr, "run_id={}\n{label}", id.as_str());
    }

    let mut interrupt_requested = false;
    let manifest = loop {
        if !interrupt_requested && interrupted.load(Ordering::Relaxed) {
            match app.interrupt(&id) {
                // A worker can finish while the interrupt request is being recorded.
                Ok(()) | Err(Error::Conflict(_)) => interrupt_requested = true,
                Err(error) => return Err(error.into()),
            }
        }
        match app.wait(&id, Duration::from_millis(25)) {
            Ok(manifest) => break manifest,
            Err(Error::Timeout) => (),
            Err(error) => return Err(Failure::new(FAILURE, error)),
        }
    };
    let warnings = manifest.warnings.iter().map(|warning| warning.as_str());
    screen::warn(warnings.filter(|warning| !said.iter().any(|known| known == warning)));
    study_tools::report_quality(&manifest);
    json(&manifest)?;
    Ok(match manifest.state {
        RunState::Completed => 0,
        RunState::Cancelled => CANCELLED,
        RunState::Interrupted => INTERRUPTED,
        RunState::Failed | RunState::Queued | RunState::Running => FAILURE,
    })
}

fn json(value: &impl Serialize) -> Result<u8> {
    let mut stdout = io::stdout().lock();
    serde_json::to_writer(&mut stdout, value).map_err(|error| Failure::new(FAILURE, error))?;
    stdout.write_all(b"\n")?;
    stdout.flush()?;
    Ok(0)
}
