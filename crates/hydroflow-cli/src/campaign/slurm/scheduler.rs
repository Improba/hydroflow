use std::{
    ffi::OsStr,
    process::Command,
    thread,
    time::{Duration, Instant},
};

use hydroflow_app::{Error, Result, model::manifest::RunId};
use serde::Serialize;

use super::{mapping::Task, submission::Submission};

pub(super) fn submit(batch_path: &str, job_name: &str) -> Result<u32> {
    let script = std::path::Path::new(batch_path).join("array.sh");
    let output = execute(
        "sbatch",
        [
            OsStr::new("--parsable"),
            OsStr::new("--hold"),
            OsStr::new(&format!("--job-name={job_name}")),
            OsStr::new(&format!("--chdir={batch_path}")),
            script.as_os_str(),
        ],
    )?;
    decimal(output.trim())
        .filter(|id| *id != 0)
        .ok_or_else(|| Error::invalid("expected a local numeric job ID from sbatch --parsable"))
}

pub(super) fn release(job_id: u32) -> Result<()> {
    execute("scontrol", ["release", &job_id.to_string()])?;
    Ok(())
}

#[derive(Serialize)]
pub(super) struct Status<'a> {
    pub job_id: u32,
    pub tasks: Vec<TaskStatus<'a>>,
}

#[derive(Serialize)]
pub(super) struct TaskStatus<'a> {
    pub index: u32,
    pub id: &'a RunId,
    pub run_id: &'a RunId,
    pub state: String,
}

impl TaskStatus<'_> {
    pub fn terminal(&self) -> bool {
        terminal(&self.state)
    }
}

fn terminal(state: &str) -> bool {
    matches!(
        state,
        "BOOT_FAIL"
            | "CANCELLED"
            | "COMPLETED"
            | "DEADLINE"
            | "FAILED"
            | "NODE_FAIL"
            | "OUT_OF_MEMORY"
            | "PREEMPTED"
            | "REVOKED"
            | "TIMEOUT"
    )
}

pub(super) fn status<'a>(submission: &Submission, tasks: &'a [Task]) -> Result<Status<'a>> {
    let mut statuses = Vec::with_capacity(tasks.len());
    for task in tasks {
        let selector = format!("{}_{}", submission.job_id, task.index);
        let output = execute("scontrol", ["-o", "show", "job", &selector])?;
        statuses.push(TaskStatus {
            index: task.index,
            id: &task.id,
            run_id: &task.run_id,
            state: task_state(&output, submission, task.index).ok_or_else(|| {
                Error::invalid(format!(
                    "Slurm did not return an unambiguous bound task for {selector}"
                ))
            })?,
        });
    }
    Ok(Status {
        job_id: submission.job_id,
        tasks: statuses,
    })
}

pub(super) fn cancel<'a>(submission: &Submission, tasks: &'a [Task]) -> Result<Status<'a>> {
    let mut snapshot = status(submission, tasks)?;
    if snapshot.tasks.iter().all(TaskStatus::terminal) {
        return Ok(snapshot);
    }
    let cancellation = execute("scancel", [submission.job_id.to_string()]);
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        snapshot = status(submission, tasks)?;
        if snapshot.tasks.iter().all(TaskStatus::terminal) {
            return Ok(snapshot);
        }
        if let Err(error) = cancellation {
            return Err(error);
        }
        if Instant::now() >= deadline {
            return Err(Error::invalid(format!(
                "Slurm job {} did not reach a terminal state after cancellation",
                submission.job_id
            )));
        }
        thread::sleep(Duration::from_millis(200));
    }
}

fn task_state(output: &str, submission: &Submission, index: u32) -> Option<String> {
    let mut lines = output.lines().filter(|line| !line.trim().is_empty());
    let line = lines.next()?;
    if lines.next().is_some()
        || decimal(field(line, "JobId")?)? == 0
        || decimal(field(line, "ArrayJobId")?)? != submission.job_id
        || field(line, "JobName")? != submission.job_name
        || !array_contains(field(line, "ArrayTaskId")?, index, submission)?
    {
        return None;
    }
    let state = field(line, "JobState")?;
    (terminal(state)
        || matches!(
            state,
            "COMPLETING"
                | "CONFIGURING"
                | "PENDING"
                | "POWER_UP_NODE"
                | "RECONFIG_FAIL"
                | "REQUEUE_FED"
                | "REQUEUE_HOLD"
                | "REQUEUED"
                | "RESIZING"
                | "RESV_DEL_HOLD"
                | "RUNNING"
                | "SIGNALING"
                | "SPECIAL_EXIT"
                | "STAGE_OUT"
                | "STOPPED"
                | "SUSPENDED"
                | "UPDATE_DB"
        ))
    .then(|| state.to_owned())
}

fn field<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let mut fields = line
        .split_ascii_whitespace()
        .filter_map(|word| word.split_once('='))
        .filter_map(|(name, value)| (name == key).then_some(value));
    let value = fields.next()?;
    fields.next().is_none().then_some(value)
}

fn array_contains(selector: &str, index: u32, submission: &Submission) -> Option<bool> {
    let selector = selector
        .strip_prefix('[')
        .and_then(|selector| selector.strip_suffix(']'))
        .unwrap_or(selector);
    let list = match selector.split_once('%') {
        Some((list, limit)) if decimal(limit)? > 0 => list,
        Some(_) => return None,
        None => selector,
    };
    let mut includes = false;
    for range in list.split(',') {
        let (first, last) = match range.split_once('-') {
            Some((first, last)) => (decimal(first)?, decimal(last)?),
            None => {
                let single = decimal(range)?;
                (single, single)
            }
        };
        if first > last || last > submission.last_task_index() {
            return None;
        }
        includes |= (first..=last).contains(&index);
    }
    Some(includes)
}

fn decimal(token: &str) -> Option<u32> {
    token
        .bytes()
        .all(|byte| byte.is_ascii_digit())
        .then(|| token.parse().ok())
        .flatten()
}

fn execute<const N: usize>(name: &str, args: [impl AsRef<OsStr>; N]) -> Result<String> {
    let output = Command::new(name)
        .args(args)
        .env("LC_ALL", "C")
        .env_remove("SLURM_CLUSTERS")
        .env_remove("SBATCH_CLUSTERS")
        .env_remove("SBATCH_ARRAY_INX")
        .env_remove("SBATCH_CPUS_PER_TASK")
        .env_remove("SBATCH_TIMELIMIT")
        .output()
        .map_err(|why| Error::invalid(format!("could not run {name}: {why}")))?;
    if !output.status.success() {
        return Err(Error::invalid(format!(
            "{name} exited with {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim(),
        )));
    }
    String::from_utf8(output.stdout)
        .map_err(|_| Error::invalid(format!("{name} returned invalid UTF-8")))
}
