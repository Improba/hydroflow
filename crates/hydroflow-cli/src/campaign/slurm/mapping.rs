use std::{collections::BTreeSet, fmt::Write};

use hydroflow_app::{
    Error, Result,
    model::{
        contract::{Count, Version1},
        manifest::{RelativePath, RunId, Sha256},
        study::Study,
    },
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256 as Hasher};

#[derive(Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct TaskMap {
    pub schema_version: Version1,
    pub max_parallel: Count,
    pub cpus_per_task: u32,
    pub time_limit_minutes: Option<u32>,
    pub tasks: Vec<Task>,
}

#[derive(Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Task {
    pub index: u32,
    pub id: RunId,
    pub run_id: RunId,
    pub study: RelativePath,
    pub resolved_study_sha256: Sha256,
    pub threads: u32,
    pub max_runtime_ms: Option<u32>,
}

impl TaskMap {
    pub fn from_studies<'a>(
        original: &[u8],
        max_parallel: Count,
        studies: impl IntoIterator<Item = (&'a RunId, &'a Study, &'a Sha256)>,
    ) -> Result<Self> {
        let studies = studies.into_iter().collect::<Vec<_>>();
        let mut hasher = Hasher::new();
        hasher.update(original);
        for (_, _, digest) in &studies {
            hasher.update(digest.as_str().as_bytes());
        }
        let hash = format!("{:x}", hasher.finalize());

        let mut ids = BTreeSet::new();
        let tasks = studies
            .into_iter()
            .enumerate()
            .map(|(index, (id, study, digest))| {
                RelativePath::new(id.as_str())?;
                if !ids.insert(id) {
                    return Err(Error::invalid(format!(
                        "duplicate batch entry ID {}",
                        id.as_str()
                    )));
                }
                let index = u32::try_from(index)
                    .map_err(|_| Error::invalid("too many Slurm array tasks"))?;
                Ok(Task {
                    index,
                    id: id.clone(),
                    run_id: RunId::new(&format!("batch-{}-{index}", &hash[..32]))?,
                    study: RelativePath::new(&format!(
                        "studies/{}/study.resolved.json",
                        id.as_str()
                    ))?,
                    resolved_study_sha256: digest.clone(),
                    threads: study.threads(),
                    max_runtime_ms: study.runtime_ms(),
                })
            })
            .collect::<Result<Vec<_>>>()?;
        let cpus_per_task = tasks
            .iter()
            .map(|task| task.threads)
            .max()
            .ok_or_else(|| Error::invalid("expected at least one array task"))?;
        let time_limit_minutes = tasks
            .iter()
            .try_fold(0, |max, task| task.max_runtime_ms.map(|ms| max.max(ms)))
            .map(|max| max.div_ceil(60_000) + 1);
        Ok(Self {
            schema_version: Version1,
            max_parallel,
            cpus_per_task,
            time_limit_minutes,
            tasks,
        })
    }

    pub fn script(&self) -> String {
        let mut script = format!(
            "#!/bin/sh\n#SBATCH --array=0-{}%{}\n#SBATCH --cpus-per-task={}\n",
            self.tasks.len() - 1,
            self.max_parallel.get(),
            self.cpus_per_task,
        );
        if let Some(minutes) = self.time_limit_minutes {
            writeln!(script, "#SBATCH --time={minutes}").expect("writing to a String succeeds");
        }
        script.push_str(
            "\nset -eu\nexec ./bin/hydroflow campaign slurm task . \"$SLURM_ARRAY_TASK_ID\"\n",
        );
        script
    }

    pub fn payload_paths(&self) -> Result<BTreeSet<RelativePath>> {
        let mut paths = [
            "array.sh",
            "bin/hydroflow",
            "bin/hydroflow-runner",
            "campaign.json",
            "tasks.json",
        ]
        .into_iter()
        .map(RelativePath::new)
        .collect::<std::result::Result<BTreeSet<_>, _>>()?;
        for task in &self.tasks {
            paths.insert(task.study.clone());
            paths.insert(source_path(&task.id)?);
        }
        Ok(paths)
    }
}

pub(super) fn source_path(id: &RunId) -> Result<RelativePath> {
    Ok(RelativePath::new(&format!(
        "studies/{}/source.json",
        id.as_str()
    ))?)
}
