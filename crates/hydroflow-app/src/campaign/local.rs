use std::{
    fs::File,
    path::{Path, PathBuf},
    thread::{self, JoinHandle},
    time::Duration,
};

use hydroflow_model::{
    contract::{Count, Timestamp, Version1},
    manifest::{RelativePath, RunId, RunManifest, RunState, Sha256},
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use time::{Date, Month, PrimitiveDateTime, Time};

use super::{PreparedCampaign, snapshot};
use crate::{Application, Error, Result, launch::allocate_id, write_json};

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CampaignReport {
    pub schema_version: Version1,
    pub campaign_id: RunId,
    pub max_parallel: Count,
    pub runs: Vec<CampaignRow>,
}

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CampaignRow {
    pub id: RunId,
    pub study: RelativePath,
    pub state: RunState,
    pub run_id: Option<RunId>,
    /// Archive directory, relative to the run root.
    pub archive: Option<RunId>,
    pub wall_time_s: Option<f64>,
    pub compute_cost_thread_s: Option<f64>,
    pub error: Option<String>,
}

struct ActiveRun {
    index: usize,
    id: RunId,
    supervisor: JoinHandle<()>,
}

impl Application {
    /// Snapshot a validated campaign and run each entry once with a fresh ID.
    /// The stop callback is polled on the coordinator thread.
    pub fn run_campaign(
        &self,
        campaign: &PreparedCampaign,
        interrupted: impl Fn() -> bool,
    ) -> Result<CampaignReport> {
        let (report, snapshot, _lease) = self.initialize_campaign(campaign)?;
        self.execute_campaign(campaign, report, &snapshot, interrupted)
    }

    pub(super) fn initialize_campaign(
        &self,
        campaign: &PreparedCampaign,
    ) -> Result<(CampaignReport, PathBuf, File)> {
        let report = CampaignReport {
            schema_version: Version1,
            campaign_id: allocate_id("campaign")?,
            max_parallel: campaign.max_parallel(),
            runs: campaign
                .runs()
                .iter()
                .map(|run| CampaignRow::queued(&run.entry))
                .collect(),
        };
        let (snapshot, lease) = snapshot::publish(self.root(), campaign, &report)?;
        Ok((report, snapshot, lease))
    }

    pub(super) fn execute_campaign(
        &self,
        campaign: &PreparedCampaign,
        mut report: CampaignReport,
        snapshot: &Path,
        interrupted: impl Fn() -> bool,
    ) -> Result<CampaignReport> {
        let result_path = snapshot.join("result.json");
        let mut active: Vec<ActiveRun> = Vec::new();
        let mut next = 0;
        let mut stopping = false;
        let mut record_error = None;
        let limit = report.max_parallel.get() as usize;

        while next < report.runs.len() || !active.is_empty() {
            if !stopping && (interrupted() || record_error.is_some()) {
                stopping = true;
                for run in &active {
                    // Established run supervision owns delivery and any stop race.
                    let _ = self.interrupt(&run.id);
                }
                let reason = if record_error.is_some() {
                    "Campaign stopped before launch because its result could not be saved."
                } else {
                    "Campaign interrupted before launch."
                };
                for row in &mut report.runs[next..] {
                    row.fail(RunState::Interrupted, reason);
                }
                next = report.runs.len();
                save(&result_path, &report, &mut record_error);
            }

            let mut slot = 0;
            while slot < active.len() {
                if active[slot].supervisor.is_finished() {
                    let run = active.swap_remove(slot);
                    let expected = campaign.runs()[run.index].resolved_sha256();
                    report.runs[run.index].finish(self, run, expected);
                    save(&result_path, &report, &mut record_error);
                } else {
                    slot += 1;
                }
            }

            if next < report.runs.len()
                && active.len() < limit
                && record_error.is_none()
                && !interrupted()
            {
                let row = &mut report.runs[next];
                match self.launch_supervised(campaign.runs()[next].study()) {
                    Ok((id, supervisor)) => {
                        row.run_id = Some(id.clone());
                        row.state = RunState::Running;
                        active.push(ActiveRun {
                            index: next,
                            id,
                            supervisor,
                        });
                    }
                    Err(why) => row.fail(RunState::Failed, why.to_string()),
                }
                next += 1;
                save(&result_path, &report, &mut record_error);
            } else if !active.is_empty() {
                thread::sleep(Duration::from_millis(5));
            }
        }

        record_error.map_or(Ok(report), Err)
    }
}

fn save(path: &Path, report: &CampaignReport, error: &mut Option<Error>) {
    if let Err(why) = write_json(path, report) {
        error.get_or_insert(why);
    }
}

impl CampaignRow {
    fn queued(entry: &super::CampaignEntry) -> Self {
        Self {
            id: entry.id.clone(),
            study: entry.study.clone(),
            state: RunState::Queued,
            run_id: None,
            archive: None,
            wall_time_s: None,
            compute_cost_thread_s: None,
            error: None,
        }
    }

    fn fail(&mut self, state: RunState, reason: impl Into<String>) {
        self.state = state;
        self.error = Some(reason.into());
    }

    fn finish(&mut self, app: &Application, run: ActiveRun, expected: &Sha256) {
        let supervisor_panicked = run.supervisor.join().is_err();
        let manifest = app.wait(&run.id, Duration::ZERO).or_else(|why| {
            // Recover an archive that was published before transient cleanup failed.
            app.archive(&run.id)
                .map(|archive| archive.manifest().clone())
                .map_err(|_| why)
        });
        match manifest {
            Ok(manifest)
                if manifest.state.is_terminal() && &manifest.resolved_study_sha256 == expected =>
            {
                self.record(manifest);
            }
            Ok(_) => self.fail(RunState::Failed, "Archive differs from the prepared run."),
            Err(_) if supervisor_panicked => {
                self.fail(RunState::Failed, "Campaign run supervisor panicked.")
            }
            Err(why) => self.fail(RunState::Failed, why.to_string()),
        }
    }

    fn record(&mut self, manifest: RunManifest) {
        self.state = manifest.state;
        self.archive = Some(manifest.run_id.clone());
        self.wall_time_s = wall_time_s(&manifest);
        self.compute_cost_thread_s = self
            .wall_time_s
            .map(|seconds| seconds * f64::from(manifest.resources.cpu_threads.get()));
        if self.state != RunState::Completed {
            self.error = manifest
                .warnings
                .last()
                .map(|warning| warning.as_str().to_owned());
        }
    }
}

fn wall_time_s(manifest: &RunManifest) -> Option<f64> {
    let start = utc(manifest.timestamps.started_at.as_ref()?)?;
    let finish = utc(manifest.timestamps.finished_at.as_ref()?)?;
    Some((finish - start).as_seconds_f64())
}

// Timestamp already validates and normalizes YYYY-MM-DDTHH:MM:SS.sssZ.
fn utc(timestamp: &Timestamp) -> Option<PrimitiveDateTime> {
    let s = timestamp.as_str();
    let month = Month::try_from(s[5..7].parse::<u8>().ok()?).ok()?;
    let date =
        Date::from_calendar_date(s[0..4].parse().ok()?, month, s[8..10].parse().ok()?).ok()?;
    let time = Time::from_hms_milli(
        s[11..13].parse().ok()?,
        s[14..16].parse().ok()?,
        s[17..19].parse().ok()?,
        s[20..23].parse().ok()?,
    )
    .ok()?;
    Some(date.with_time(time))
}
