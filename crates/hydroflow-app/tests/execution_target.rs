#![cfg(unix)]

use std::{
    fs,
    os::unix::fs::{PermissionsExt, symlink},
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
    time::Duration,
};

use hydroflow_app::{
    Application, LaunchPolicy, Target, operations, runner_identity, validate_study,
};
use hydroflow_model::manifest::{ExecutionTarget, RunId, RunState};
use serde_json::{Value, json};

const DUMMY: &[u8] = include_bytes!("../../hydroflow-model/examples/dummy.json");
const HYDRAULIC: &[u8] = include_bytes!("../../hydroflow-model/examples/hydraulic.json");
const TIMEOUT: Duration = Duration::from_secs(10);

struct Installation {
    root: PathBuf,
    app: Application,
}

impl Installation {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let index = NEXT.fetch_add(1, Ordering::Relaxed);
        let root =
            std::env::temp_dir().join(format!("hydroflow-target-{}-{index}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let cpu = root.join("hydroflow-runner");
        symlink(env!("CARGO_BIN_EXE_hydroflow-runner"), &cpu).unwrap();
        let app = Application::new(&root.join("runs"), &cpu).unwrap();
        Self { root, app }
    }

    fn write_companion(&self, script: &str) {
        let staging = self.root.join("new-runner");
        fs::write(&staging, format!("#!/bin/sh\n{script}\n")).unwrap();
        fs::set_permissions(&staging, fs::Permissions::from_mode(0o700)).unwrap();
        fs::rename(staging, self.root.join("hydroflow-cuda-runner")).unwrap();
    }

    fn companion_with_identity(&self, identity: &Value) {
        let quoted = identity.to_string().replace('\'', "'\\''");
        self.write_companion(&format!(
            "if [ \"$1\" = --probe ]; then\n\
                 [ \"$#\" -eq 2 ] && [ \"$2\" -eq 1 ] || exit 5\n\
                 printf '%s\\n' '{quoted}'\n\
                 exit 0\n\
             fi\n\
             attempts=0\n\
             while [ ! -f \"$1/.active/$2/cancel\" ] && [ \"$attempts\" -lt 1000 ]; do\n\
                 /bin/sleep 0.02\n\
                 attempts=$((attempts+1))\n\
             done\n\
             exit 7"
        ));
    }

    fn rejected(&self, input: &[u8], message: &str) {
        let error = operations::launch_on(&self.app, input, LaunchPolicy::Fresh, Target::Cuda)
            .err()
            .expect("CUDA preflight should reject the request")
            .to_string();
        assert!(error.contains(message), "{error}");
        assert!(self.app.list().unwrap().runs.is_empty());
        assert_eq!(
            fs::read_dir(self.app.root().join(".active"))
                .unwrap()
                .count(),
            0
        );
    }
}

impl Drop for Installation {
    fn drop(&mut self) {
        for entry in self.app.list().unwrap_or_default().runs {
            if !entry.state.is_terminal() {
                let _ = self.app.cancel(&entry.run_id);
                let _ = self.app.wait(&entry.run_id, TIMEOUT);
            }
        }
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn cuda_identity(device: &str) -> Value {
    let mut identity = serde_json::to_value(runner_identity(1).unwrap()).unwrap();
    identity["execution"] = json!({
        "target": "cuda",
        "device": device,
        "build": {
            "driver_api": 13000,
            "nvrtc": "12.8",
            "architecture": "compute_89",
            "fmad": false,
            "ftz": false,
            "prec_div": true,
            "prec_sqrt": true,
        },
    });
    identity
}

#[test]
fn rejects_unavailable_or_incompatible_cuda_before_queuing() {
    let installation = Installation::new();
    installation.rejected(b"[]", "JSON object");
    installation.rejected(DUMMY, "requires the swe_2d model");
    installation.rejected(HYDRAULIC, "CUDA runner is not installed");

    installation.write_companion("printf '%s\\n' 'No CUDA device is visible' >&2\nexit 1");
    installation.rejected(HYDRAULIC, "No CUDA device is visible");
    installation.write_companion("printf '%s\\n' 'Install NVRTC' >&2\nexit 1");
    installation.rejected(HYDRAULIC, "Install NVRTC");
    installation.write_companion("while :; do printf 'unexpected probe output\\n'; done");
    installation.rejected(HYDRAULIC, "probe exceeded its output limit");

    installation
        .companion_with_identity(&serde_json::to_value(runner_identity(1).unwrap()).unwrap());
    installation.rejected(HYDRAULIC, "must report a CUDA device and build");
    let mut identity = cuda_identity("Probe device A");
    identity["commit"] = json!("d".repeat(40));
    installation.companion_with_identity(&identity);
    installation.rejected(HYDRAULIC, "from the same build as the launcher");
}

#[test]
fn reuses_only_matching_target_and_device() {
    let installation = Installation::new();
    let app = &installation.app;
    let study = validate_study(HYDRAULIC).unwrap();
    let cpu_id = app.launch(&study, LaunchPolicy::Fresh).unwrap();
    let cpu = app.wait(&cpu_id, TIMEOUT).unwrap();
    assert_eq!(cpu.state, RunState::Completed);
    assert_eq!(cpu.engine.execution, ExecutionTarget::default());
    assert_eq!(
        app.launch_on(&study, LaunchPolicy::Reuse, Target::Cpu)
            .unwrap(),
        cpu_id
    );

    installation.companion_with_identity(&cuda_identity("Probe device A"));
    let result = operations::launch_on(app, HYDRAULIC, LaunchPolicy::Reuse, Target::Cuda).unwrap();
    let json = serde_json::to_value(result).unwrap();
    let cuda_id: RunId = serde_json::from_value(json["run_id"].clone()).unwrap();
    assert_ne!(cuda_id, cpu_id);
    let cuda = app.inspect(&cuda_id).unwrap();
    assert_eq!(cuda.resolved_study_sha256, cpu.resolved_study_sha256);
    assert!(
        matches!(cuda.engine.execution, ExecutionTarget::Cuda { device, .. } if device.as_str() == "Probe device A")
    );
    assert_eq!(
        app.launch_on(&study, LaunchPolicy::Reuse, Target::Cuda)
            .unwrap(),
        cuda_id
    );

    installation.companion_with_identity(&cuda_identity("Probe device B"));
    let second = app
        .launch_on(&study, LaunchPolicy::Reuse, Target::Cuda)
        .unwrap();
    assert_ne!(second, cuda_id);
    assert_eq!(app.launch(&study, LaunchPolicy::Reuse).unwrap(), cpu_id);
}
