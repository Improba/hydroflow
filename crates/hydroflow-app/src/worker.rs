use std::{
    fs::{self, File, OpenOptions},
    io::Write,
    path::Path,
    sync::Arc,
};

#[cfg(feature = "measure-output")]
use std::time::{Duration, Instant};

use hydroflow_engine::{
    RunError, SYNTHETIC_WARNING_MESSAGE, SyntheticEvent, SyntheticStep, run_dummy,
    solver2d::{BoundaryBalance, Restart},
};
use hydroflow_model::{
    contract::{Finite, Index, Label},
    hydraulic::HydraulicStudy,
    manifest::{EngineProvenance, ExecutionTarget, ExitCode, RunId, RunManifest, RunState},
    study::{FieldName, Model, Study},
};
use hydroflow_store::{ArchiveWriter, FieldFrame, RunArchive, SeriesSample};

use crate::{Error, Result, RunEvent, now, write_json};

mod checkpoint;
mod diagnostics;
pub(crate) mod hydraulic;
mod stop;

use stop::StopRequests;

pub(crate) fn check_resume(parent: &RunArchive, engine: &EngineProvenance) -> Result<()> {
    let study = parent.study().hydraulic_study()?;
    checkpoint::load(parent, engine, &study)?;
    Ok(())
}

/// Receives the accepted step, time, depth and two discharges, and cumulative
/// boundary balance. Returning false ends integration at this state.
pub type HydraulicObserver<'a> =
    dyn FnMut(u64, f64, [&[f64]; 3], BoundaryBalance) -> std::result::Result<bool, String> + 'a;

/// Hydraulic integration supplied by a dedicated accelerator runner.
pub trait HydraulicBackend {
    /// Verify the actual runtime provenance against `expected` before calling
    /// the observer. Report the initial or restored state and every accepted
    /// update on the calling thread, clipping updates to the absolute output
    /// clock. Propagate observer errors and stop immediately on false.
    fn integrate(
        &mut self,
        study: &HydraulicStudy,
        restart: Option<&Restart>,
        period_s: Option<u32>,
        expected: &EngineProvenance,
        observer: &mut HydraulicObserver<'_>,
    ) -> std::result::Result<(), String>;
}

/// Runs a queued CPU study inside the dedicated CPU runner process.
pub fn execute(root: &Path, id: &RunId) -> Result<()> {
    execute_with_backend(root, id, None)
}

/// Runs a queued CUDA study inside the dedicated accelerator runner process.
pub fn execute_accelerated(
    root: &Path,
    id: &RunId,
    backend: &mut dyn HydraulicBackend,
) -> Result<()> {
    execute_with_backend(root, id, Some(backend))
}

fn execute_with_backend(
    root: &Path,
    id: &RunId,
    backend: Option<&mut dyn HydraulicBackend>,
) -> Result<()> {
    #[cfg(feature = "measure-output")]
    let worker_started = Instant::now();
    let live = root.join(".active").join(id.as_str());
    let lease = File::open(live.join("lease"))?;
    lease.lock_shared()?;
    let stop = StopRequests::install(&live)?;
    let manifest_path = live.join("manifest.json");
    let mut manifest: RunManifest = serde_json::from_slice(&fs::read(&manifest_path)?)?;
    manifest.validate()?;
    if manifest.engine.commit.as_str() != env!("HYDROFLOW_COMMIT")
        || manifest.engine.toolchain.as_str() != env!("HYDROFLOW_COMPILER")
        || manifest.engine.version.as_str() != env!("CARGO_PKG_VERSION")
    {
        return Err(Error::invalid(
            "install the runner from the same build as the launcher",
        ));
    }
    match (&manifest.engine.execution, backend.is_some()) {
        (ExecutionTarget::Cuda { .. }, false) => {
            return Err(Error::invalid("this runner only supports CPU execution"));
        }
        (ExecutionTarget::Cpu {}, true) => {
            return Err(Error::invalid("this runner only supports CUDA execution"));
        }
        _ => {}
    }
    if &manifest.run_id != id || manifest.state != RunState::Queued {
        return Err(Error::invalid(
            "worker requires a queued manifest for this run ID",
        ));
    }
    let study: Arc<Study> = Arc::new(serde_json::from_slice(&fs::read(live.join("study.json"))?)?);
    #[cfg(feature = "measure-output")]
    let started = Instant::now();
    let mut archive = ArchiveWriter::shared(
        root,
        id.clone(),
        Arc::clone(&study),
        manifest.engine.precision,
    )?;
    #[cfg(feature = "measure-output")]
    let mut output_time = started.elapsed();
    if study.threads() != manifest.engine.threads.get() {
        return Err(Error::invalid(
            "queued study worker count differs from the manifest",
        ));
    }
    if study.model != manifest.model {
        return Err(Error::invalid(
            "queued study model differs from the manifest",
        ));
    }
    if study.domain.terrain_metadata != manifest.terrain_metadata {
        return Err(Error::invalid(
            "queued study terrain_metadata differs from the manifest",
        ));
    }
    if archive.study_sha256() != &manifest.resolved_study_sha256 {
        return Err(Error::invalid(
            "queued study hash differs from the manifest",
        ));
    }

    let terminal = if stop.queued_cancelled()? {
        RunState::Cancelled
    } else {
        #[cfg(feature = "measure-output")]
        let started = Instant::now();
        let live_events = OpenOptions::new()
            .append(true)
            .open(live.join("events.jsonl"))?;
        manifest.state = RunState::Running;
        manifest.timestamps.started_at = Some(now().max(manifest.timestamps.queued_at.clone()));
        manifest.resources.cpu_threads = Index::new(manifest.engine.threads.get())?;
        write_json(&manifest_path, &manifest)?;
        #[cfg(feature = "measure-output")]
        {
            output_time += started.elapsed();
        }
        let mut output = Output {
            archive: &mut archive,
            live_events,
            manifest: &mut manifest,
            manifest_path: &manifest_path,
            #[cfg(feature = "measure-output")]
            output_time: &mut output_time,
        };
        match study.model {
            Model::Dummy => output.run_dummy(&study, &stop)?,
            Model::Swe2d => output.run_hydraulic(root, &study, &stop, backend)?,
        }
    };

    let last_timestamp = manifest
        .timestamps
        .started_at
        .as_ref()
        .unwrap_or(&manifest.timestamps.queued_at);
    manifest.timestamps.finished_at = Some(now().max(last_timestamp.clone()));
    manifest.state = terminal;
    if terminal == RunState::Completed
        || (terminal == RunState::Cancelled && manifest.timestamps.started_at.is_some())
    {
        manifest.exit_code = Some(ExitCode(0));
    } else if terminal == RunState::Failed {
        manifest.exit_code = Some(ExitCode(1));
    }
    #[cfg(feature = "measure-output")]
    let started = Instant::now();
    archive.finish(manifest)?;
    #[cfg(feature = "measure-output")]
    {
        output_time += started.elapsed();
        let worker_time = worker_started.elapsed();
        eprintln!("hydroflow-output-nanos={}", output_time.as_nanos());
        eprintln!("hydroflow-worker-nanos={}", worker_time.as_nanos());
        #[cfg(target_os = "linux")]
        if let Some(rss) = worker_peak_rss_kib() {
            eprintln!("hydroflow-worker-peak-rss-kib={rss}");
        }
    }
    Ok(())
}

#[cfg(all(feature = "measure-output", target_os = "linux"))]
fn worker_peak_rss_kib() -> Option<u64> {
    let status = fs::read_to_string("/proc/self/status").ok()?;
    let rss = status
        .lines()
        .find_map(|line| line.strip_prefix("VmHWM:"))?;
    let mut fields = rss.split_whitespace();
    let kib = fields.next()?.parse().ok()?;
    (fields.next() == Some("kB") && fields.next().is_none()).then_some(kib)
}

struct Output<'a> {
    archive: &'a mut ArchiveWriter,
    live_events: File,
    manifest: &'a mut RunManifest,
    manifest_path: &'a Path,
    #[cfg(feature = "measure-output")]
    output_time: &'a mut Duration,
}

impl Output<'_> {
    fn run_dummy(&mut self, study: &Study, stop: &StopRequests) -> Result<RunState> {
        if let Some(state) = stop.state()? {
            return Ok(state);
        }

        let mut requested = Ok(None);
        let outcome = run_dummy(
            study,
            |event| {
                #[cfg(feature = "measure-output")]
                let started = Instant::now();
                let result = self.consume(event);
                #[cfg(feature = "measure-output")]
                {
                    *self.output_time += started.elapsed();
                }
                result
            },
            || {
                requested = stop.state();
                !matches!(requested, Ok(None))
            },
        )
        .map_err(|error| match error {
            RunError::InvalidStudy(error) => error.into(),
            RunError::Consumer(error) => error,
        })?;

        match outcome {
            hydroflow_engine::SyntheticOutcome::Completed(_) => Ok(RunState::Completed),
            hydroflow_engine::SyntheticOutcome::Cancelled(_) => {
                requested?.ok_or_else(|| Error::invalid("missing stop reason"))
            }
        }
    }

    fn consume(&mut self, event: SyntheticEvent<'_>) -> Result<()> {
        match event {
            SyntheticEvent::Progress(progress) => {
                for diagnostic in progress.diagnostics() {
                    let name = match diagnostic.name {
                        FieldName::DummySignal => "dummy_signal",
                        FieldName::DummyEastComponent => "dummy_east_component",
                        FieldName::DummyNorthComponent => "dummy_north_component",
                        _ => return Err(Error::invalid("unexpected field from the dummy engine")),
                    };
                    for (statistic, value) in [("min", diagnostic.min), ("max", diagnostic.max)] {
                        self.archive.append_series(&SeriesSample {
                            elapsed_s: progress.step.elapsed_s,
                            name: format!("{name}_{statistic}"),
                            value: Finite::new(value)?,
                        })?;
                    }
                }
                self.append_synthetic_event(progress.step, None)?;
            }
            SyntheticEvent::Frame(frame) => {
                let values: Vec<_> = frame
                    .fields()
                    .map(|(field, values)| (field.name, values))
                    .collect();
                self.archive.append_frame(FieldFrame {
                    elapsed_s: frame.step.elapsed_s,
                    values: &values,
                })?;
            }
            SyntheticEvent::Warning(step) => {
                self.manifest
                    .warnings
                    .push(Label::new(SYNTHETIC_WARNING_MESSAGE)?);
                write_json(self.manifest_path, self.manifest)?;
                self.append_synthetic_event(step, Some(SYNTHETIC_WARNING_MESSAGE.to_owned()))?;
            }
        }
        Ok(())
    }

    fn append_synthetic_event(
        &mut self,
        step: SyntheticStep,
        warning: Option<String>,
    ) -> Result<()> {
        self.append_event(RunEvent {
            step: step.step,
            total_steps: step.total_steps,
            elapsed_s: step.elapsed_s,
            warning,
        })
    }

    fn append_event(&mut self, event: RunEvent) -> Result<()> {
        let mut value = serde_json::to_value(event)?;
        value.sort_all_objects();
        self.archive.append_event(&value)?;
        let mut line = serde_json::to_vec(&value)?;
        line.push(b'\n');
        self.live_events.write_all(&line)?;
        Ok(())
    }
}
