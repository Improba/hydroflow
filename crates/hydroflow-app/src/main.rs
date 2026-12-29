//! Private entry point for one process per local run.
use hydroflow_app::{Error, Result, execute, model::manifest::RunId};
use std::{env, path::PathBuf, process::ExitCode};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("synthetic worker failed: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let mut args = env::args_os().skip(1);
    let root = PathBuf::from(
        args.next()
            .ok_or_else(|| Error::invalid("missing run root"))?,
    );
    let id = args
        .next()
        .and_then(|id| id.into_string().ok())
        .ok_or_else(|| Error::invalid("missing run ID"))?;
    if args.next().is_some() {
        return Err(Error::invalid("expected run root and ID only"));
    }
    execute(&root, &RunId::new(&id)?)
}
