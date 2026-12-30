use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::PathBuf,
    process::{Command, Output, Stdio},
};

use super::Workspace;

const TOOLS: [&str; 3] = ["sbatch", "scontrol", "scancel"];

pub(super) struct Scheduler<'a> {
    workspace: &'a Workspace,
    directory: PathBuf,
    batch: &'static str,
}

impl<'a> Scheduler<'a> {
    pub(super) fn new(workspace: &'a Workspace, batch: &'static str) -> Self {
        let directory = workspace.0.join(format!("scheduler for {batch}"));
        fs::create_dir(&directory).unwrap();
        for tool in TOOLS {
            let path = directory.join(tool);
            fs::write(&path, include_bytes!("../fixtures/slurm/scheduler.sh")).unwrap();
            fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
        }
        Self {
            workspace,
            directory,
            batch,
        }
    }

    pub(super) fn reply(&self, tool: &str, stdout: &str) {
        fs::write(self.directory.join(format!("{tool}.stdout")), stdout).unwrap();
    }

    pub(super) fn calls(&self, tool: &str) -> Vec<Vec<String>> {
        let file = self.directory.join(format!("{tool}.calls"));
        if !file.exists() {
            return Vec::new();
        }
        fs::read_to_string(file)
            .unwrap()
            .split_terminator("\n\n")
            .map(|call| call.lines().map(str::to_owned).collect())
            .collect()
    }

    pub(super) fn cli(&self, operation: &str, extra: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_hydroflow"))
            .current_dir(&self.workspace.0)
            .env_clear()
            .env("PATH", &self.directory)
            .env("HYDROFLOW_TEST_BATCH", self.workspace.0.join(self.batch))
            .env("LC_ALL", "C")
            .args(["campaign", "slurm", operation, self.batch])
            .args(extra)
            .stdin(Stdio::null())
            .output()
            .unwrap()
    }
}
