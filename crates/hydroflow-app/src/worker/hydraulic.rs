pub(crate) mod warnings;

use std::{
    path::Path,
    time::{Duration, Instant},
};

use hydroflow_engine::solver2d::{
    BoundaryBalance, Enriched, Workers, integrate_threaded_with_workers,
};
use hydroflow_model::{
    contract::Label,
    coordinates::RowOrder,
    hydraulic::{HydraulicStudy, MAX_STEPS},
    manifest::RunState,
    study::{FieldName, Study},
};
use hydroflow_store::{FieldFrame, RunArchive};

use super::{
    HydraulicBackend, Output, StopRequests, checkpoint,
    diagnostics::{History, MapScratch},
};
use crate::{Error, Result, RunEvent, hazard::HazardMaps, write_json};
use warnings::count;
pub(super) use warnings::{notes, physics_warnings};

pub(crate) const DEADLINE_WARNING: &str =
    "Runtime limit reached. Resume the run to continue from its latest checkpoint.";
pub(crate) const SIGNAL_WARNING: &str =
    "Stop requested. Resume the run to continue from its latest checkpoint.";

impl Output<'_> {
    pub(super) fn run_hydraulic(
        &mut self,
        root: &Path,
        study: &Study,
        stop: &StopRequests,
        backend: Option<&mut dyn HydraulicBackend>,
    ) -> Result<RunState> {
        #[cfg(feature = "measure-output")]
        let preparation_started = Instant::now();
        let (hydraulic, refinement) = study.refined_study()?;
        let notes = notes(study, &hydraulic, refinement.as_ref())?;
        let (restart, history, hazard, frames) = if let Some(parent_id) =
            &self.manifest.resumed_from
        {
            let parent = RunArchive::open(&root.join(parent_id.as_str()))?;
            if &parent.manifest().run_id != parent_id
                || parent.manifest().resolved_study_sha256 != self.manifest.resolved_study_sha256
            {
                return Err(Error::invalid("resume parent differs from the queued run"));
            }
            let saved = checkpoint::load(&parent, &self.manifest.engine, &hydraulic)?;
            self.archive.copy_prefix(&parent)?;
            let physics = physics_warnings(saved.restart.balance).map(|(_, warning)| warning);
            self.manifest.warnings = (notes.iter().cloned().chain(physics))
                .map(|warning| Label::new(&warning))
                .collect::<std::result::Result<_, _>>()?;
            write_json(self.manifest_path, self.manifest)?;
            (
                Some(saved.restart),
                saved.history,
                saved.hazard,
                saved.frames,
            )
        } else {
            let hazard = HazardMaps::new(study, &hydraulic);
            let history = History::new(&hydraulic).with_fine_cells(study, &hydraulic);
            (None, history, hazard, 0)
        };
        let expected = self.manifest.engine.clone();
        let mut run = Integration {
            output: self,
            study,
            hydraulic: &hydraulic,
            stop,
            history,
            hazard,
            map_scratch: MapScratch::default(),
            started: Instant::now(),
            limit: study
                .runtime_ms()
                .map(|ms| Duration::from_millis(u64::from(ms))),
            initial_step: restart.as_ref().map_or(0, |saved| saved.step),
            restoring: restart.is_some(),
            accepted_time: restart.as_ref().map(|saved| saved.time),
            period_s: study.period_s(),
            frames,
            last_progress: None,
            terminal: RunState::Completed,
            notes: notes.len(),
            balance: BoundaryBalance::default(),
        };
        if !run.restoring && !notes.is_empty() {
            run.note(notes)?;
        }
        let mut observer_error = None;
        #[cfg(feature = "measure-output")]
        let mut timing = IntegrationTiming::new(preparation_started);
        #[cfg(feature = "measure-output")]
        let output_before = *run.output.output_time;
        let period = Some(run.period_s);
        let threads = study.threads() as usize;
        let mut observe = |step,
                           time,
                           state: [&[f64]; 3],
                           balance,
                           extra: Enriched<'_>,
                           workers: &Workers<'_>| {
            #[cfg(feature = "measure-output")]
            let entered = timing.enter(step, workers);
            let result = run.observe(step, time, state, balance, extra, workers);
            #[cfg(feature = "measure-output")]
            timing.leave(entered);
            result.map_err(|error| {
                observer_error = Some(error);
                "hydraulic observation failed".to_owned()
            })
        };
        let outcome = match backend {
            Some(backend) => Workers::with(threads, |workers| {
                backend.integrate(
                    &hydraulic,
                    restart.as_ref(),
                    period,
                    &expected,
                    &mut |step, time, state, balance| {
                        observe(step, time, state, balance, Enriched::NONE, workers)
                    },
                )?;
                Ok(workers.count())
            }),
            None => integrate_threaded_with_workers(
                &hydraulic,
                restart.as_ref(),
                period,
                threads,
                observe,
            ),
        };
        #[cfg(feature = "measure-output")]
        let integration_ended = Instant::now();
        run.refresh()?;
        #[cfg(feature = "measure-output")]
        let stream_time = *run.output.output_time - output_before;
        if let Some(error) = observer_error {
            return run.failure(&error.to_string());
        }
        #[cfg(feature = "measure-output")]
        let mut final_diagnostics = Duration::ZERO;
        if run.accepted_time.is_some() {
            run.output.manifest.diagnostics = Some(run.history.summary()?);
            let maxima = run.history.maxima(&hydraulic)?;
            #[cfg(feature = "measure-output")]
            let write_started = Instant::now();
            run.output.archive.write_maxima(&maxima)?;
            if let Some(hazard) = &run.hazard {
                run.output
                    .archive
                    .write_hazard_with(|output| hazard.write(output))?;
            }
            #[cfg(feature = "measure-output")]
            {
                final_diagnostics = write_started - integration_ended;
                *run.output.output_time += write_started.elapsed();
            }
        }
        match outcome {
            Err(message) => return run.failure(&message),
            Ok(count) if count != threads => {
                return run.failure("the worker pool differs from the requested thread count");
            }
            Ok(_)
                if run.terminal == RunState::Completed
                    && run.accepted_time != Some(f64::from(study.step_count())) =>
            {
                return run.failure("the hydraulic backend stopped before the requested time");
            }
            Ok(_) => {
                #[cfg(feature = "measure-output")]
                timing.report(integration_ended, stream_time, final_diagnostics);
            }
        }
        Ok(run.terminal)
    }
}

struct Integration<'a, 'output> {
    output: &'a mut Output<'output>,
    study: &'a Study,
    hydraulic: &'a HydraulicStudy,
    stop: &'a StopRequests,
    history: History,
    hazard: Option<HazardMaps>,
    map_scratch: MapScratch,
    started: Instant,
    limit: Option<Duration>,
    initial_step: u64,
    restoring: bool,
    accepted_time: Option<f64>,
    period_s: u32,
    frames: usize,
    last_progress: Option<u32>,
    terminal: RunState,
    /// Warnings known before the run. They come first.
    notes: usize,
    /// Of the last accepted step.
    balance: BoundaryBalance,
}

impl Integration<'_, '_> {
    fn observe(
        &mut self,
        step: u64,
        time: f64,
        state: [&[f64]; 3],
        balance: BoundaryBalance,
        enriched: Enriched<'_>,
        workers: &Workers<'_>,
    ) -> Result<bool> {
        let elapsed_s = time as u32;
        if !std::mem::take(&mut self.restoring) {
            self.history.observe(
                self.hydraulic,
                step,
                time,
                state,
                balance,
                enriched.opening_flows(),
                Some((workers, &mut self.map_scratch)),
            )?;
            self.history.observe_fine(enriched.fine_depths())?;
            if let Some(hazard) = &mut self.hazard {
                hazard.observe(step, time, state, workers);
            }
            self.accepted_time = Some(time);
            self.warn(balance)?;
            let next_tick = self.frames as u64 * u64::from(self.period_s);
            if time == next_tick as f64 {
                #[cfg(feature = "measure-output")]
                let write_started = Instant::now();
                self.frame(elapsed_s, state)?;
                self.progress(elapsed_s)?;
                #[cfg(feature = "measure-output")]
                {
                    *self.output.output_time += write_started.elapsed();
                }
            }
        }

        // The last accepted update completes the run even if a stop arrives
        // during it. A spent global step budget is a solver failure.
        if time == f64::from(self.study.step_count()) || step == MAX_STEPS {
            return Ok(true);
        }
        let warning = match self.stop.state()? {
            Some(RunState::Interrupted) => SIGNAL_WARNING,
            Some(RunState::Cancelled) => {
                self.terminal = RunState::Cancelled;
                self.progress(elapsed_s)?;
                return Ok(false);
            }
            _ if step > self.initial_step
                && self
                    .limit
                    .is_some_and(|limit| self.started.elapsed() >= limit) =>
            {
                DEADLINE_WARNING
            }
            _ => return Ok(true),
        };
        checkpoint::write(
            self.output.archive,
            self.output.manifest,
            &self.history,
            self.frames,
            step,
            time,
            state,
            balance,
            enriched,
        )?;
        self.output.manifest.warnings.push(Label::new(warning)?);
        self.terminal = RunState::Interrupted;
        self.progress(elapsed_s)?;
        Ok(false)
    }

    fn frame(&mut self, elapsed_s: u32, state: [&[f64]; 3]) -> Result<()> {
        let fields = field_values(self.study, self.hydraulic, state);
        let values: Vec<_> = fields
            .iter()
            .map(|(field, values)| (*field, values.as_slice()))
            .collect();
        let samples = self.history.samples(elapsed_s)?;
        let level =
            (self.study.stores_divided_level()).then(|| self.history.divided_level(self.hydraulic));
        let frame = FieldFrame {
            elapsed_s,
            values: &values,
        };
        (self.output.archive).append_divided_frame(frame, level.as_deref())?;
        for sample in samples {
            self.output.archive.append_series(&sample)?;
        }
        self.frames += 1;
        Ok(())
    }

    fn warn(&mut self, balance: BoundaryBalance) -> Result<()> {
        self.balance = balance;
        let known = self.output.manifest.warnings.len() - self.notes;
        if count(balance) == known {
            return Ok(());
        }
        #[cfg(feature = "measure-output")]
        let write_started = Instant::now();
        for (time, message) in physics_warnings(balance).skip(known) {
            self.output.manifest.warnings.push(Label::new(&message)?);
            self.event(time as u32, Some(message))?;
        }
        let result = write_json(self.output.manifest_path, self.output.manifest);
        #[cfg(feature = "measure-output")]
        {
            *self.output.output_time += write_started.elapsed();
        }
        result
    }

    /// Write again the warnings that name the last time of what they tell.
    fn refresh(&mut self) -> Result<()> {
        let warnings = &mut self.output.manifest.warnings[self.notes..];
        for (warning, (_, message)) in warnings.iter_mut().zip(physics_warnings(self.balance)) {
            *warning = Label::new(&message)?;
        }
        Ok(())
    }

    /// Tell what the study implies before its first step.
    fn note(&mut self, notes: Vec<String>) -> Result<()> {
        for message in notes {
            self.output.manifest.warnings.push(Label::new(&message)?);
            self.event(0, Some(message))?;
        }
        write_json(self.output.manifest_path, self.output.manifest)
    }

    fn progress(&mut self, elapsed_s: u32) -> Result<()> {
        if self.last_progress != Some(elapsed_s) {
            self.event(elapsed_s, None)?;
            self.last_progress = Some(elapsed_s);
        }
        Ok(())
    }

    fn event(&mut self, elapsed_s: u32, warning: Option<String>) -> Result<()> {
        self.output.append_event(RunEvent {
            step: elapsed_s,
            total_steps: self.study.step_count(),
            elapsed_s,
            warning,
        })
    }

    fn failure(&mut self, message: &str) -> Result<RunState> {
        let time = self.accepted_time.unwrap_or(0.0);
        let context = format!("Hydraulic calculation failed at t={time:e} s. ");
        let advice = " Review study inputs. See events for details.";
        let available = 160 - context.len() - advice.len();
        let cause = if message.chars().count() > available {
            message.rsplit(": ").next().unwrap_or(message)
        } else {
            message
        };
        let label: String = cause
            .chars()
            .filter(|ch| !ch.is_ascii_control())
            .take(available)
            .collect();
        self.output
            .manifest
            .warnings
            .push(Label::new(&format!("{context}{label}{advice}"))?);
        write_json(self.output.manifest_path, self.output.manifest)?;
        self.event(time as u32, Some(format!("{context}{message}{advice}")))?;
        Ok(RunState::Failed)
    }
}

#[cfg(feature = "measure-output")]
struct IntegrationTiming {
    preparation: Duration,
    started: Instant,
    setup: Duration,
    solver: Duration,
    observer: Duration,
    last_exit: Option<Instant>,
    last_step: u64,
    observations: u64,
    effective_workers: usize,
}

#[cfg(feature = "measure-output")]
impl IntegrationTiming {
    fn new(preparation_started: Instant) -> Self {
        let started = Instant::now();
        Self {
            preparation: started - preparation_started,
            started,
            setup: Duration::ZERO,
            solver: Duration::ZERO,
            observer: Duration::ZERO,
            last_exit: None,
            last_step: 0,
            observations: 0,
            effective_workers: 0,
        }
    }

    fn enter(&mut self, step: u64, workers: &Workers<'_>) -> Instant {
        let entered = Instant::now();
        if let Some(last_exit) = self.last_exit {
            self.solver += entered - last_exit;
        } else {
            self.setup = entered - self.started;
            self.effective_workers = workers.count();
        }
        self.last_step = step;
        self.observations += 1;
        entered
    }

    fn leave(&mut self, entered: Instant) {
        let exited = Instant::now();
        self.observer += exited - entered;
        self.last_exit = Some(exited);
    }

    fn report(self, ended: Instant, output: Duration, final_diagnostics: Duration) {
        let teardown = self.last_exit.map_or(Duration::ZERO, |last| ended - last);
        let timing = serde_json::json!({
            "preparation": self.preparation.as_nanos(),
            "setup": self.setup.as_nanos(),
            "solver": self.solver.as_nanos(),
            "observer": self.observer.as_nanos(),
            "stream_output": output.as_nanos(),
            "teardown": teardown.as_nanos(),
            "final_diagnostics": final_diagnostics.as_nanos(),
            "last_step": self.last_step,
            "observations": self.observations,
            "effective_workers": self.effective_workers,
        });
        eprintln!("hydroflow-hydraulic-nanos={timing}");
    }
}

pub(super) fn field_values(
    study: &Study,
    hydraulic: &HydraulicStudy,
    [h, qx, qy]: [&[f64]; 3],
) -> Vec<(FieldName, Vec<f64>)> {
    let north_first = study.domain.grid.row_order == RowOrder::NorthToSouth;
    study
        .outputs
        .fields
        .iter()
        .map(|field| {
            let mut values = Vec::with_capacity(h.len());
            for row in 0..hydraulic.ny {
                let row = if north_first {
                    hydraulic.ny - 1 - row
                } else {
                    row
                };
                let span = row * hydraulic.nx..(row + 1) * hydraulic.nx;
                let discharge = match field.name {
                    FieldName::Depth => {
                        values.extend_from_slice(&h[span]);
                        continue;
                    }
                    FieldName::VelocityEast => qx,
                    FieldName::VelocityNorth => qy,
                    _ => unreachable!("validated hydraulic field"),
                };
                values.extend(span.map(|i| {
                    if h[i] <= hydraulic.dry_depth {
                        0.0
                    } else {
                        discharge[i] / h[i]
                    }
                }));
            }
            (field.name, values)
        })
        .collect()
}
