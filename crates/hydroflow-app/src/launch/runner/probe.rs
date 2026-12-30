use std::{
    io::{self, Read},
    os::unix::process::CommandExt,
    process::{Child, Command, Output, Stdio},
    thread,
    time::{Duration, Instant},
};

use hydroflow_model::manifest::EngineProvenance;
use rustix::{
    fs::{OFlags, fcntl_setfl},
    process::{Pid, Signal, kill_process_group},
};

use crate::{Error, Result};

const LIMIT: usize = 8 * 1024;
const TIMEOUT: Duration = Duration::from_secs(20);

pub(super) fn run(mut command: Command, threads: u32) -> Result<EngineProvenance> {
    let mut child = command
        .arg("--probe")
        .arg(threads.to_string())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0)
        .spawn()
        .map_err(|why| Error::invalid(format!("Could not start hydroflow-cuda-runner: {why}")))?;
    let output = collect(&mut child, TIMEOUT).inspect_err(|_| {
        if let Some(pid) = Pid::from_raw(child.id() as i32) {
            let _ = kill_process_group(pid, Signal::KILL);
        }
        let _ = child.kill();
        let _ = child.wait();
    })?;
    if !output.status.success() {
        return Err(Error::invalid(format!(
            "CUDA runner probe failed ({}): {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim(),
        )));
    }
    serde_json::from_slice(&output.stdout)
        .map_err(|why| Error::invalid(format!("Incompatible CUDA runner probe response: {why}")))
}

fn collect(child: &mut Child, timeout: Duration) -> Result<Output> {
    let mut out = child.stdout.take().expect("piped probe stdout");
    let mut err = child.stderr.take().expect("piped probe stderr");
    fcntl_setfl(&out, OFlags::NONBLOCK).map_err(io::Error::from)?;
    fcntl_setfl(&err, OFlags::NONBLOCK).map_err(io::Error::from)?;
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let start = Instant::now();
    loop {
        let stdout_done = drain(&mut out, &mut stdout)?;
        let stderr_done = drain(&mut err, &mut stderr)?;
        if stdout_done
            && stderr_done
            && let Some(status) = child.try_wait()?
        {
            return Ok(Output {
                status,
                stdout,
                stderr,
            });
        }
        if start.elapsed() >= timeout {
            return Err(Error::invalid(
                "CUDA runner probe timed out. Check the CUDA driver and NVRTC installation.",
            ));
        }
        thread::sleep(Duration::from_millis(5));
    }
}

fn drain(input: &mut impl Read, bytes: &mut Vec<u8>) -> Result<bool> {
    let read = input
        .take((LIMIT + 1 - bytes.len()) as u64)
        .read_to_end(bytes);
    if bytes.len() > LIMIT {
        return Err(Error::invalid(
            "CUDA runner probe exceeded its output limit.",
        ));
    }
    match read {
        Ok(_) => Ok(true),
        Err(why) if why.kind() == io::ErrorKind::WouldBlock => Ok(false),
        Err(why) => Err(why.into()),
    }
}
