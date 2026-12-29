//! Record the actual compiler and source revision, including in linked worktrees.
use std::{env, path::Path, process::Command};

fn output(mut command: Command) -> String {
    let result = command.output().expect("run build provenance command");
    assert!(
        result.status.success(),
        "build metadata unavailable: {command:?}"
    );
    String::from_utf8(result.stdout)
        .expect("UTF-8 build metadata")
        .trim()
        .to_owned()
}

fn git(args: &[&str]) -> String {
    let mut command = Command::new("git");
    command.args(args);
    output(command)
}

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-env-changed=HYDROFLOW_BUILD_COMMIT");
    println!("cargo::rerun-if-env-changed=GITHUB_SHA");
    let commit = if Path::new("../../.git").exists() {
        for name in ["HEAD", &git(&["rev-parse", "--symbolic-full-name", "HEAD"])] {
            let path = git(&["rev-parse", "--git-path", name]);
            println!("cargo::rerun-if-changed={path}");
        }
        git(&["rev-parse", "--verify", "HEAD"])
    } else {
        env::var("HYDROFLOW_BUILD_COMMIT")
            .expect("build from a Git checkout or supply its HYDROFLOW_BUILD_COMMIT")
    };
    assert!(
        commit.len() == 40
            && commit
                .bytes()
                .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
    );
    println!("cargo::rustc-env=HYDROFLOW_COMMIT={commit}");
    let mut rustc = Command::new(env::var_os("RUSTC").expect("Cargo provides RUSTC"));
    rustc.arg("--version");
    println!("cargo::rustc-env=HYDROFLOW_COMPILER={}", output(rustc));
}
