//! Exécutable des cas de validation de HydroFlow.
//!
//! Il découvre les cas, les contrôle, génère la matrice et écrit le rapport d'un profil.
//! Il ne lie jamais le moteur : en D1, il le lancera en sous-processus.

mod check;
mod discover;
mod fields;
mod matrix;
mod model;
mod report;

use discover::{Discovery, Loaded};
use model::{PROFILES, profile_rank};
use std::path::Path;
use std::process::ExitCode;

const USAGE: &str = "usage :
  xtask list [--profile <profil>] [--json]
  xtask check
  xtask matrix [--check]
  xtask run <profil> [--case <id>]
profils : smoke, rapide, standard, etendu, campagne";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = match dispatch(&args) {
        Ok(code) => code,
        Err(Failure::Usage(msg)) => {
            eprintln!("xtask : {msg}\n{USAGE}");
            2
        }
        Err(Failure::Fatal(msg, code)) => {
            eprintln!("xtask : {msg}");
            code
        }
    };
    ExitCode::from(code)
}

enum Failure {
    Usage(String),
    Fatal(String, u8),
}

fn dispatch(args: &[String]) -> Result<u8, Failure> {
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["list", rest @ ..] => {
            let profile = option(rest, "--profile", &["--json"])?;
            list(profile, rest.contains(&"--json"))
        }
        ["check"] => cmd_check(),
        ["matrix"] => cmd_matrix(false),
        ["matrix", "--check"] => cmd_matrix(true),
        ["run", profile, rest @ ..] if !profile.starts_with("--") => {
            let case = option(rest, "--case", &[])?;
            cmd_run(profile, case)
        }
        [] => Err(Failure::Usage("aucune commande donnée".into())),
        _ => Err(Failure::Usage(format!(
            "arguments non reconnus : {}",
            words.join(" ")
        ))),
    }
}

/// Lit `<name> <valeur>` parmi `rest`, qui ne doit contenir que cette option et `flags`.
fn option<'a>(rest: &[&'a str], name: &str, flags: &[&str]) -> Result<Option<&'a str>, Failure> {
    let mut value = None;
    let mut i = 0;
    while i < rest.len() {
        if rest[i] == name && i + 1 < rest.len() && value.is_none() {
            value = Some(rest[i + 1]);
            i += 2;
        } else if flags.contains(&rest[i]) {
            i += 1;
        } else {
            return Err(Failure::Usage(format!(
                "option non reconnue ou incomplète : {}",
                rest[i]
            )));
        }
    }
    Ok(value)
}

fn load(unreadable_code: u8) -> Result<(std::path::PathBuf, Discovery), Failure> {
    let root = discover::find_root().map_err(|m| Failure::Fatal(m, unreadable_code))?;
    let found = discover::discover(&root).map_err(|m| Failure::Fatal(m, unreadable_code))?;
    Ok((root, found))
}

fn rank_of(profile: &str) -> Result<usize, Failure> {
    profile_rank(profile).ok_or_else(|| {
        Failure::Usage(format!(
            "profil « {profile} » inconnu ; profils des cas : {}",
            PROFILES.join(", ")
        ))
    })
}

/// Cas actifs qui tournent dans `profile` : non retirés, profil minimal au plus `profile`.
fn in_profile(cases: &[Loaded], rank: usize) -> Vec<&Loaded> {
    cases
        .iter()
        .filter(|l| l.case.status != "retired")
        .filter(|l| profile_rank(&l.case.profile).is_some_and(|r| r <= rank))
        .collect()
}

fn list(profile: Option<&str>, json: bool) -> Result<u8, Failure> {
    let rank = profile.map(rank_of).transpose()?;
    let (_, found) = load(2)?;
    if !found.unreadable.is_empty() {
        for u in &found.unreadable {
            eprintln!("{} : {}", u.rel_path, u.message);
        }
        return Err(Failure::Fatal(
            format!("{} case.toml illisible(s)", found.unreadable.len()),
            2,
        ));
    }
    let shown: Vec<&Loaded> = match rank {
        Some(r) => in_profile(&found.cases, r),
        None => found.cases.iter().collect(),
    };
    if json {
        print!("{}", report::list_json(&shown));
        return Ok(0);
    }
    let header = ["identifiant", "famille", "classe", "profil", "état"];
    let rows: Vec<[&str; 5]> = shown
        .iter()
        .map(|l| {
            let c = &l.case;
            [c.id.as_str(), &c.family, &c.class, &c.profile, &c.status]
        })
        .collect();
    let mut widths = header.map(|h| h.chars().count());
    for row in &rows {
        for (w, cell) in widths.iter_mut().zip(row) {
            *w = (*w).max(cell.chars().count());
        }
    }
    for row in std::iter::once(&header).chain(rows.iter()) {
        let cells: Vec<String> = row
            .iter()
            .zip(widths)
            .map(|(c, w)| format!("{c:<w$}"))
            .collect();
        println!("{}", cells.join("  ").trim_end());
    }
    eprintln!("{} cas listé(s)", rows.len());
    Ok(0)
}

fn run_check(root: &Path, found: &Discovery) -> bool {
    let errors = check::check_all(root, found);
    for e in &errors {
        eprintln!("{e}");
    }
    let total = found.cases.len() + found.unreadable.len();
    if errors.is_empty() {
        println!("xtask check : {total} cas contrôlé(s), aucune erreur");
        true
    } else {
        eprintln!(
            "xtask check : {} erreur(s) sur {total} cas ; corrigez les fichiers cités",
            errors.len()
        );
        false
    }
}

fn cmd_check() -> Result<u8, Failure> {
    let (root, found) = load(1)?;
    Ok(if run_check(&root, &found) { 0 } else { 1 })
}

fn cmd_matrix(check_only: bool) -> Result<u8, Failure> {
    let (root, found) = load(1)?;
    if !found.unreadable.is_empty() {
        for u in &found.unreadable {
            eprintln!("{} : {}", u.rel_path, u.message);
        }
        return Err(Failure::Fatal(
            "matrice non générée : corrigez d'abord les fichiers cités".into(),
            1,
        ));
    }
    let text = matrix::render(&found.cases);
    let path = root.join(matrix::MATRIX_PATH);
    if check_only {
        let current = std::fs::read_to_string(&path).unwrap_or_default();
        if current == text {
            println!("{} est à jour", matrix::MATRIX_PATH);
            return Ok(0);
        }
        eprintln!(
            "{} n'est pas à jour : régénérez-le avec `cargo run --locked --offline \
             --manifest-path xtask/Cargo.toml -- matrix` et ajoutez-le au commit",
            matrix::MATRIX_PATH
        );
        return Ok(1);
    }
    write(&path, &text, matrix::MATRIX_PATH)?;
    println!("{} écrit ({} cas)", matrix::MATRIX_PATH, found.cases.len());
    Ok(0)
}

fn cmd_run(profile: &str, only: Option<&str>) -> Result<u8, Failure> {
    let rank = rank_of(profile)?;
    let (root, found) = load(1)?;
    if !run_check(&root, &found) {
        return Ok(1);
    }
    let mut selected = in_profile(&found.cases, rank);
    if let Some(id) = only {
        selected.retain(|l| l.case.id == id);
        if selected.is_empty() {
            return Err(Failure::Fatal(
                format!(
                    "le cas « {id} » n'existe pas, est retiré ou ne tourne pas dans le profil {profile}"
                ),
                1,
            ));
        }
    }
    let ctx = report::Context::collect(&root);
    let rel = format!("validation/reports/{profile}.json");
    write(
        &root.join(&rel),
        &report::run_report(profile, &ctx, &selected),
        &rel,
    )?;
    println!(
        "{} cas au verdict waiting-engine (aucun moteur) ; rapport écrit : {rel}",
        selected.len()
    );
    Ok(0)
}

fn write(path: &Path, text: &str, shown: &str) -> Result<(), Failure> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)
            .map_err(|e| Failure::Fatal(format!("{shown} : dossier non créé ({e})"), 1))?;
    }
    std::fs::write(path, text)
        .map_err(|e| Failure::Fatal(format!("{shown} : écriture impossible ({e})"), 1))
}
