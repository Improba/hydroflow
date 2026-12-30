use std::{
    env,
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

use hydroflow_model::{
    contract::{Count, Label},
    manifest::{EngineProvenance, ExecutionTarget, FloatPrecision, GitCommit},
    study::{Model, Study},
};

use crate::{Error, Result};

mod probe;

/// The execution backend requested by the caller.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Target {
    #[default]
    Cpu,
    Cuda,
}

impl From<&ExecutionTarget> for Target {
    fn from(execution: &ExecutionTarget) -> Self {
        match execution {
            ExecutionTarget::Cpu {} => Self::Cpu,
            ExecutionTarget::Cuda { .. } => Self::Cuda,
        }
    }
}

/// Identity shared by the launcher and its workers, before selecting a backend.
pub fn runner_identity(threads: u32) -> Result<EngineProvenance> {
    let cpu = fs::read_to_string("/proc/cpuinfo")
        .ok()
        .and_then(|text| {
            text.lines()
                .filter_map(|line| line.split_once(':'))
                .find(|(key, _)| key.trim() == "model name")
                .map(|(_, value)| value.trim().to_owned())
        })
        .unwrap_or_default();
    let machine = format!("{} {} {}", env::consts::OS, env::consts::ARCH, cpu);
    Ok(EngineProvenance {
        version: Label::new(env!("CARGO_PKG_VERSION"))?,
        commit: GitCommit::new(env!("HYDROFLOW_COMMIT"))?,
        toolchain: Label::new(env!("HYDROFLOW_COMPILER"))?,
        machine: Label::new(machine.trim())?,
        threads: Count::new(threads)?,
        precision: FloatPrecision::F64,
        execution: ExecutionTarget::default(),
    })
}

pub(super) struct Runner {
    program: PathBuf,
    visible_devices: Option<OsString>,
    nvrtc_dir: Option<PathBuf>,
}

impl Runner {
    pub(super) fn select(
        cpu: &Path,
        study: &Study,
        target: Target,
    ) -> Result<(Self, EngineProvenance)> {
        let mut engine = runner_identity(study.threads())?;
        if target == Target::Cpu {
            return Ok((
                Self {
                    program: cpu.to_owned(),
                    visible_devices: None,
                    nvrtc_dir: None,
                },
                engine,
            ));
        }
        if study.model != Model::Swe2d {
            return Err(Error::invalid("CUDA execution requires the swe_2d model."));
        }
        let program = cpu.with_file_name("hydroflow-cuda-runner");
        if !program.try_exists()? {
            return Err(Error::invalid(
                "CUDA runner is not installed. Install hydroflow-cuda-runner next to hydroflow-runner.",
            ));
        }
        let runner = Self {
            program,
            visible_devices: env::var_os("CUDA_VISIBLE_DEVICES"),
            nvrtc_dir: env::var_os("HYDROFLOW_NVRTC_DIR")
                .map(|dir| nvrtc_dir(Path::new(&dir)))
                .transpose()?,
        };
        let observed = probe::run(runner.command(), study.threads())?;
        if !matches!(
            observed.execution,
            ExecutionTarget::Cuda { build: Some(_), .. }
        ) {
            return Err(Error::invalid(
                "Incompatible CUDA runner. The probe must report a CUDA device and build.",
            ));
        }
        engine.execution = observed.execution.clone();
        if engine != observed {
            return Err(Error::invalid(
                "Incompatible CUDA runner. Install hydroflow-cuda-runner from the same build as the launcher.",
            ));
        }
        Ok((runner, engine))
    }

    pub(super) fn command(&self) -> Command {
        let mut command = Command::new(&self.program);
        command.env_clear().stdin(Stdio::null());
        if let Some(devices) = &self.visible_devices {
            command.env("CUDA_VISIBLE_DEVICES", devices);
        }
        if let Some(dir) = &self.nvrtc_dir {
            command.env("LD_LIBRARY_PATH", dir);
        }
        command
    }
}

fn nvrtc_dir(path: &Path) -> Result<PathBuf> {
    let invalid =
        || Error::invalid("HYDROFLOW_NVRTC_DIR must name one absolute NVRTC library directory.");
    if !path.is_absolute() {
        return Err(invalid());
    }
    let path = path
        .canonicalize()
        .map_err(|why| Error::invalid(format!("Cannot open HYDROFLOW_NVRTC_DIR: {why}")))?;
    // The dynamic linker interprets these bytes as separators or expansion tokens.
    if !path.is_dir()
        || path
            .as_os_str()
            .as_encoded_bytes()
            .iter()
            .any(|byte| matches!(byte, b':' | b';' | b'$'))
    {
        return Err(invalid());
    }
    Ok(path)
}
