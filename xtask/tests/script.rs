//! `scripts/validate.sh` (C7 à C9), sur une copie du script dans un dépôt jetable où
//! l'exécutable xtask et cargo sont remplacés par des scripts témoins.

use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

struct Sandbox {
    dir: PathBuf,
    /// Dossier qui sert seul de PATH : outils système utiles, sans cargo.
    bin: PathBuf,
}

struct Out {
    code: i32,
    stdout: String,
    stderr: String,
}

fn write_exec(path: &Path, body: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, body).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

fn bash() -> String {
    let out = Command::new("sh")
        .args(["-c", "command -v bash"])
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn touch(path: &Path, date: &str) {
    assert!(
        Command::new("touch")
            .args(["-d", date])
            .arg(path)
            .status()
            .unwrap()
            .success()
    );
}

impl Sandbox {
    fn new() -> Sandbox {
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("script {}-{n}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../scripts/validate.sh");
        write_exec(
            &dir.join("scripts/validate.sh"),
            &fs::read_to_string(script).unwrap(),
        );
        fs::create_dir_all(dir.join("docs")).unwrap();
        for f in [
            "Cargo.toml",
            "Cargo.lock",
            "xtask/Cargo.toml",
            "xtask/src/main.rs",
            "crates/hydroflow-model/Cargo.toml",
            "crates/hydroflow-model/src/lib.rs",
            "scripts/cordoba.py",
            "validation/cases/example/case.toml",
        ] {
            fs::create_dir_all(dir.join(f).parent().unwrap()).unwrap();
            fs::write(dir.join(f), "x").unwrap();
            touch(&dir.join(f), "2020-01-01");
        }
        write_exec(
            &dir.join("target/release/xtask"),
            "#!/bin/sh\nif [ \"$1\" = --build-inputs-sha256 ]; then cat cargo.sha; else echo \"xtask $*\"; fi\n",
        );
        let bin = dir.join("outils");
        fs::create_dir_all(&bin).unwrap();
        for tool in ["dirname", "find", "cat", "sh", "echo", "python3"] {
            let found = Command::new("bash")
                .args(["-c", &format!("command -v {tool}")])
                .output()
                .unwrap();
            let path = String::from_utf8_lossy(&found.stdout).trim().to_string();
            if path.starts_with('/') {
                symlink(path, bin.join(tool)).unwrap();
            }
        }
        Sandbox { dir, bin }
    }

    /// Lance le script avec un environnement vide, sauf PATH et `env`.
    fn run(&self, cwd: &Path, script: &str, args: &[&str], env: &[(&str, &str)]) -> Out {
        let mut cmd = Command::new(bash());
        cmd.arg(script)
            .args(args)
            .current_dir(cwd)
            .env_clear()
            .env("PATH", &self.bin);
        for (k, v) in env {
            cmd.env(k, v);
        }
        let out = cmd.output().unwrap();
        Out {
            code: out.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        }
    }

    fn here(&self, args: &[&str], env: &[(&str, &str)]) -> Out {
        self.run(&self.dir, "scripts/validate.sh", args, env)
    }

    fn fake_cargo(&self, code: u8) -> PathBuf {
        let log = self.dir.join("cargo.log");
        let body = format!(
            "#!/bin/sh\necho \"$CARGO_NET_OFFLINE $*\" > \"{}\"\necho \"$HYDROFLOW_XTASK_BUILD_INPUTS_SHA256\" > cargo.sha\nexit {code}\n",
            log.display()
        );
        write_exec(&self.bin.join("cargo"), &body);
        log
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

#[test]
fn transmet_le_profil_et_le_cas() {
    let s = Sandbox::new();
    let out = s.here(&["smoke", "--case", "a01-x"], &[]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert_eq!(out.stdout, "xtask run smoke --case a01-x\n");
    assert_eq!(s.here(&["--list"], &[]).stdout, "xtask list\n");
}

#[test]
fn un_cas_vide_est_refuse() {
    let s = Sandbox::new();
    for args in [
        &["smoke", "--case", ""][..],
        &["--list", "--case", ""],
        &[""],
    ] {
        let out = s.here(args, &[]);
        assert_eq!(out.code, 2, "{args:?}");
        assert!(
            out.stdout.is_empty(),
            "xtask ne doit pas être lancé : {}",
            out.stdout
        );
    }
}

#[test]
fn cdpath_et_chemin_d_appel_sans_effet() {
    let s = Sandbox::new();
    let out = s.here(&["--list"], &[("CDPATH", ".")]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert_eq!(out.stdout, "xtask list\n");
    let help = s.run(
        &s.dir.join("docs"),
        "../scripts/validate.sh",
        &["--help"],
        &[],
    );
    assert_eq!(help.code, 0, "{}", help.stderr);
    assert!(help.stdout.starts_with("usage :"));
}

#[test]
fn options_repetees_refusees() {
    let s = Sandbox::new();
    for args in [
        &["smoke", "--case", "a", "--case", "b"][..],
        &["--list", "--list"],
    ] {
        let out = s.here(args, &[]);
        assert_eq!(out.code, 2, "{args:?}");
        assert!(out.stderr.contains("donné deux fois"), "{}", out.stderr);
        assert!(out.stdout.is_empty());
    }
}

#[test]
fn cargo_present_toujours_appele_hors_reseau_par_defaut() {
    let s = Sandbox::new();
    let log = s.fake_cargo(0);
    assert_eq!(
        s.here(&["--list"], &[]).code,
        0,
        "binaire récent : cargo appelé quand même"
    );
    let line = fs::read_to_string(&log).unwrap();
    assert!(
        line.starts_with("true build --quiet --profile release --locked -p xtask"),
        "{line}"
    );
    assert_eq!(
        s.here(&["--list"], &[("CARGO_NET_OFFLINE", "false")]).code,
        0
    );
    assert!(fs::read_to_string(&log).unwrap().starts_with("false build"));
}

#[test]
fn echec_de_cargo_transmis() {
    let s = Sandbox::new();
    s.fake_cargo(42);
    let out = s.here(&["--list"], &[]);
    assert_eq!(out.code, 42);
    assert!(out.stdout.is_empty(), "xtask ne doit pas être lancé");
}

#[test]
fn selected_cargo_profile_and_target_directory_determine_the_binary() {
    let s = Sandbox::new();
    let log = s.fake_cargo(0);
    let ci_binary = s.dir.join("custom target/ci/xtask");
    fs::create_dir_all(ci_binary.parent().unwrap()).unwrap();
    fs::rename(s.dir.join("target/release/xtask"), ci_binary).unwrap();
    let out = s.here(
        &["--list"],
        &[
            ("CARGO_PROFILE", "ci"),
            ("CARGO_TARGET_DIR", "custom target"),
        ],
    );
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert_eq!(out.stdout, "xtask list\n");
    assert_eq!(
        fs::read_to_string(log).unwrap(),
        "true build --quiet --profile ci --locked -p xtask\n"
    );
}

#[test]
fn sans_cargo_binaire_existant_avec_avertissement() {
    let s = Sandbox::new();
    let out = s.here(&["--list"], &[]);
    assert_eq!(out.code, 0, "HOME absent toléré : {}", out.stderr);
    assert_eq!(out.stdout, "xtask list\n");
    assert!(
        out.stderr
            .contains("binaire non reconstruit, à ne pas employer pour une preuve de porte"),
        "{}",
        out.stderr
    );
}

#[test]
fn sans_cargo_ni_binaire_code_2() {
    let s = Sandbox::new();
    fs::remove_file(s.dir.join("target/release/xtask")).unwrap();
    let out = s.here(
        &["--list"],
        &[("HOME", s.dir.join("vide").to_str().unwrap())],
    );
    assert_eq!(out.code, 2);
    assert!(out.stderr.contains("cargo introuvable"), "{}", out.stderr);
}

#[test]
fn un_binaire_perime_est_refuse_apres_modification_antidatee() {
    for changed in [
        "Cargo.toml",
        "Cargo.lock",
        "xtask/src/main.rs",
        "crates/hydroflow-model/Cargo.toml",
        "crates/hydroflow-model/src/lib.rs",
        "scripts/cordoba.py",
        "validation/cases/example/case.toml",
    ] {
        let s = Sandbox::new();
        s.fake_cargo(0);
        assert_eq!(s.here(&["--list"], &[]).code, 0);
        let source = s.dir.join(changed);
        fs::write(&source, "changed content").unwrap();
        touch(&source, "2000-01-01");
        write_exec(&s.bin.join("cargo"), "#!/bin/sh\nexit 0\n");
        let out = s.here(&["--list"], &[]);
        assert_eq!(out.code, 2, "{changed}: {}", out.stderr);
        assert!(out.stdout.is_empty());
        assert!(
            out.stderr
                .contains("ne correspond pas au contenu des sources")
        );
    }
}

#[test]
fn ci_and_scientific_runs_compile_the_same_verified_inputs() {
    let sandbox = Sandbox::new();
    let cargo_log = sandbox.fake_cargo(0);
    let digest = sandbox.here(&["--build-inputs-sha256"], &[]);
    assert_eq!(digest.code, 0, "{}", digest.stderr);
    assert!(!cargo_log.exists());
    assert_eq!(digest.stdout.trim().len(), 64);
    assert_eq!(sandbox.here(&["--list"], &[]).code, 0);
    assert_eq!(
        digest.stdout,
        fs::read_to_string(sandbox.dir.join("cargo.sha")).unwrap()
    );
}
