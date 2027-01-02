//! Independent case verification. The engine is accessed through the CLI only.

#![cfg_attr(not(test), deny(clippy::disallowed_methods))]

mod check;
mod csv;
mod discover;
mod execution;
mod family;
mod fields;
mod fsguard;
mod git;
mod lock;
mod manifest;
mod matrix;
mod metrics;
mod model;
mod order;
mod output;
mod policy;
mod refs;
mod report;
mod trace;

use discover::{Discovery, Loaded, Root};
use model::{PROFILES, profile_rank};
use std::collections::BTreeSet;
use std::path::Path;
use std::process::ExitCode;
use std::sync::OnceLock;

const USAGE: &str = "usage : xtask [--root <chemin> [--no-git]] <commande>
  xtask list [--profile <profil>] [--json]
  xtask check [--allow-empty]
  xtask lock
  xtask matrix [--check] [--allow-empty]
  xtask policy
  xtask run <profil> [--case <id>] [--cli <path> [--scheme <kind>]] [--allow-empty]
  xtask control-smoke --cli <path>
  xtask check-worker-identity STUDY REFERENCE_CLI CANDIDATE_CLI
  xtask oracle-inputs OUTPUT_DIR
profils : smoke, rapide, standard, etendu, campagne
racine : celle du worktree git ; hors git, --root <chemin> --no-git est obligatoire";

/// Options globales, lues avant la commande.
static GLOBAL: OnceLock<(Option<String>, bool)> = OnceLock::new();

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args == ["--build-inputs-sha256"] {
        println!("{}", report::BUILD_INPUTS_SHA256.unwrap_or(""));
        return ExitCode::SUCCESS;
    }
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

/// Options lues après la commande.
#[derive(Default)]
struct Opts<'a> {
    flags: Vec<&'a str>,
    profile: Option<&'a str>,
    case: Option<&'a str>,
    cli: Option<&'a str>,
    scheme: Option<&'a str>,
}

impl Opts<'_> {
    fn has(&self, flag: &str) -> bool {
        self.flags.contains(&flag)
    }
}

/// Lit `rest`, qui ne peut contenir que les drapeaux `flags` et les options `options`.
fn parse<'a>(rest: &[&'a str], flags: &[&str], options: &[&str]) -> Result<Opts<'a>, Failure> {
    let mut o = Opts::default();
    let mut i = 0;
    while i < rest.len() {
        let word = rest[i];
        if flags.contains(&word) && !o.flags.contains(&word) {
            o.flags.push(word);
            i += 1;
            continue;
        }
        let value = rest
            .get(i + 1)
            .copied()
            .filter(|v| !v.is_empty() && !v.starts_with("--"));
        let slot = match word {
            "--profile" if options.contains(&word) => &mut o.profile,
            "--case" if options.contains(&word) => &mut o.case,
            "--cli" if options.contains(&word) => &mut o.cli,
            "--scheme" if options.contains(&word) => &mut o.scheme,
            _ => {
                return Err(Failure::Usage(format!(
                    "option non reconnue ou répétée : « {word} »"
                )));
            }
        };
        match (value, slot.is_none()) {
            (Some(v), true) => *slot = Some(v),
            _ => {
                return Err(Failure::Usage(format!(
                    "{word} attend une valeur non vide, une seule fois"
                )));
            }
        }
        i += 2;
    }
    Ok(o)
}

fn dispatch(args: &[String]) -> Result<u8, Failure> {
    let mut words: Vec<&str> = args.iter().map(String::as_str).collect();
    let (mut root, mut no_git) = (None, false);
    loop {
        match words.as_slice() {
            ["--root", r, ..] if root.is_none() && !r.is_empty() && !r.starts_with("--") => {
                root = Some(r.to_string());
                words.drain(..2);
            }
            ["--no-git", ..] if !no_git => {
                no_git = true;
                words.remove(0);
            }
            ["--root" | "--no-git", ..] => {
                return Err(Failure::Usage(
                    "--root attend un chemin ; chaque option globale une seule fois".into(),
                ));
            }
            _ => break,
        }
    }
    let _ = GLOBAL.set((root, no_git));
    match words.as_slice() {
        ["list", rest @ ..] => {
            let o = parse(rest, &["--json"], &["--profile"])?;
            list(o.profile, o.has("--json"))
        }
        ["check", rest @ ..] => {
            cmd_check(parse(rest, &["--allow-empty"], &[])?.has("--allow-empty"))
        }
        ["lock"] => cmd_lock(),
        ["matrix", rest @ ..] => {
            let o = parse(rest, &["--check", "--allow-empty"], &[])?;
            cmd_matrix(o.has("--check"), o.has("--allow-empty"))
        }
        ["policy"] => {
            let (explicit, no_git) = GLOBAL.get().cloned().unwrap_or_default();
            let root = discover::resolve_root(explicit.as_deref(), no_git)
                .map_err(|error| Failure::Fatal(error, 2))?;
            policy::run(&root.path).map_err(|error| Failure::Fatal(error, 1))
        }
        ["run", profile, rest @ ..] if !profile.starts_with("--") => {
            let o = parse(rest, &["--allow-empty"], &["--case", "--cli", "--scheme"])?;
            if o.scheme.is_some() && o.cli.is_none() {
                return Err(Failure::Usage("--scheme requires --cli".into()));
            }
            cmd_run(profile, &o, false)
        }
        ["check-worker-identity", study, reference, candidate] => {
            execution::check_identity(Path::new(study), Path::new(reference), Path::new(candidate))
                .map_err(|why| Failure::Fatal(why, 1))?;
            Ok(0)
        }
        ["oracle-inputs", output] if !output.is_empty() && !output.starts_with("--") => {
            let (root, found) = load()?;
            if !run_check(&root, &found, false) {
                return Ok(1);
            }
            execution::export_oracle_inputs(&root.path, &found.cases, Path::new(output))
                .map_err(|why| Failure::Fatal(why, 1))?;
            Ok(0)
        }
        ["control-smoke", rest @ ..] => {
            let o = parse(rest, &[], &["--cli"])?;
            if o.cli.is_none() {
                return Err(Failure::Usage("control-smoke requires --cli".into()));
            }
            cmd_run("smoke", &o, true)
        }
        [] => Err(Failure::Usage("aucune commande donnée".into())),
        _ => Err(Failure::Usage(format!(
            "arguments non reconnus : {}",
            words.join(" ")
        ))),
    }
}

/// Racine et cas découverts. Un défaut de structure est fatal (code 2).
fn load() -> Result<(Root, Discovery), Failure> {
    let (explicit, no_git) = GLOBAL.get().cloned().unwrap_or_default();
    let root =
        discover::resolve_root(explicit.as_deref(), no_git).map_err(|m| Failure::Fatal(m, 2))?;
    let found = discover::discover(&root.path).map_err(|errs| {
        for e in &errs {
            eprintln!("{e}");
        }
        Failure::Fatal(
            format!("{} défaut(s) de structure dans validation/", errs.len()),
            2,
        )
    })?;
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
    let (_, found) = load()?;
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

/// Contrôle complet (verrou compris). Faux si une erreur est trouvée ou si le corpus est vide.
fn run_check(root: &Root, found: &Discovery, allow_empty: bool) -> bool {
    if !root.git {
        println!(
            "xtask : suivi git non contrôlé (--no-git), archive à ne pas employer comme preuve de porte"
        );
    }
    let mut errors = check::check_all(&root.path, root.git, found, true);
    let total = found.cases.len() + found.unreadable.len();
    if total == 0 && !allow_empty {
        errors.push(
            "aucun cas trouvé sous validation/cases : le corpus a disparu ou n'est pas à sa place ; \
             ajoutez --allow-empty seulement si c'est voulu"
                .into(),
        );
    }
    for e in &errors {
        eprintln!("{e}");
    }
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

fn cmd_check(allow_empty: bool) -> Result<u8, Failure> {
    let (root, found) = load()?;
    Ok(if run_check(&root, &found, allow_empty) {
        0
    } else {
        1
    })
}

fn cmd_lock() -> Result<u8, Failure> {
    let (root, found) = load()?;
    let errors = check::check_all(&root.path, root.git, &found, false);
    if !errors.is_empty() {
        for e in &errors {
            eprintln!("{e}");
        }
        return Err(Failure::Fatal(
            "verrou non écrit : corrigez d'abord les cas cités".into(),
            1,
        ));
    }
    write(&root, lock::LOCK_PATH, &lock::render(&root.path, &found))?;
    let ready = found
        .cases
        .iter()
        .filter(|l| l.case.status == "ready")
        .count();
    println!("{} écrit ({ready} cas prêt(s))", lock::LOCK_PATH);
    Ok(0)
}

fn cmd_matrix(check_only: bool, allow_empty: bool) -> Result<u8, Failure> {
    let (root, found) = load()?;
    if !run_check(&root, &found, allow_empty) {
        eprintln!("xtask matrix : la matrice n'est ni générée ni comparée tant que check échoue");
        return Ok(1);
    }
    let text = matrix::generate(&root.path, &found.cases).map_err(|m| Failure::Fatal(m, 1))?;
    if check_only {
        let current =
            output::read(&root.path, matrix::MATRIX_PATH).map_err(|m| Failure::Fatal(m, 1))?;
        if current.as_deref() == Some(text.as_str()) {
            println!("{} est à jour", matrix::MATRIX_PATH);
            return Ok(0);
        }
        eprintln!(
            "{} n'est pas à jour : régénérez-le avec `cargo run --locked --offline \
             -p xtask -- matrix` et ajoutez-le au commit",
            matrix::MATRIX_PATH
        );
        return Ok(1);
    }
    write(&root, matrix::MATRIX_PATH, &text)?;
    println!("{} écrit ({} cas)", matrix::MATRIX_PATH, found.cases.len());
    Ok(0)
}

fn cmd_run(profile: &str, options: &Opts, control: bool) -> Result<u8, Failure> {
    let only = options.case;
    let rank = rank_of(profile)?;
    let (root, found) = load()?;
    if !run_check(&root, &found, options.has("--allow-empty")) {
        return Ok(if control { 2 } else { 1 });
    }
    let mut selected = in_profile(&found.cases, rank);
    // Results of another scheme never replace those of the reference scheme.
    let label = options
        .scheme
        .map_or_else(|| profile.to_owned(), |kind| format!("{profile}--{kind}"));
    let rel = match only {
        None if control => execution::CONTROL_REPORT.into(),
        None if options.scheme.is_some() => format!("validation/reports/partial/{label}.json"),
        None => format!("validation/reports/{profile}.json"),
        Some(id) => {
            selected.retain(|l| l.case.id == id);
            if selected.is_empty() {
                return Err(Failure::Fatal(
                    format!(
                        "le cas « {id} » n'existe pas, est retiré ou ne tourne pas \
                         dans le profil {profile}"
                    ),
                    1,
                ));
            }
            format!("validation/reports/partial/{label}--{id}.json")
        }
    };
    let ctx =
        report::Context::collect(&root.path, root.git).map_err(|error| Failure::Fatal(error, 2))?;
    let cli = options
        .cli
        .map(|path| execution::Cli::open(Path::new(path), options.scheme))
        .transpose()
        .map_err(|error| Failure::Fatal(error, 2))?;
    let control_capabilities: Option<BTreeSet<String>> = control.then(|| {
        selected
            .iter()
            .filter(|l| l.case.status == "ready")
            .flat_map(|l| l.case.requires.iter().cloned())
            .collect()
    });
    let evaluate = |item: &&Loaded| {
        execution::evaluate(
            &root.path,
            &item.case,
            cli.as_ref(),
            control_capabilities.as_ref(),
        )
    };
    let outcomes: Vec<_> = if profile == "smoke" && !control && only.is_none() && cli.is_some() {
        execution::smoke::ordered(&selected, evaluate)
    } else {
        selected.iter().map(evaluate).collect()
    };
    output::write(
        &root.path,
        &rel,
        &report::run_report(
            profile,
            only,
            &ctx,
            &selected,
            &outcomes,
            cli.as_ref(),
            control_capabilities.as_ref(),
        ),
    )
    .map_err(|error| Failure::Fatal(error, if control { 2 } else { 1 }))?;
    let failures = outcomes
        .iter()
        .filter(|outcome| outcome.verdict == "fail")
        .count();
    let passed = outcomes
        .iter()
        .filter(|outcome| outcome.verdict == "pass")
        .count();
    let ready = selected.iter().filter(|l| l.case.status == "ready").count();
    let execution_errors = outcomes
        .iter()
        .filter(|outcome| outcome.verdict == "execution-error")
        .count();
    let skipped = outcomes
        .iter()
        .filter(|outcome| matches!(outcome.verdict, "skipped" | "waiting-engine"))
        .count();
    println!(
        "{} cases, {ready} ready, {passed} passed, {skipped} skipped, {failures} failed, \
         {execution_errors} execution errors. Report {rel}",
        selected.len()
    );
    if control && (failures != ready || ready == 0) {
        return Err(Failure::Fatal(
            "negative-control evidence is incomplete".into(),
            2,
        ));
    }
    if execution_errors > 0 {
        return Ok(2);
    }
    Ok(u8::from(failures > 0))
}

fn write(root: &Root, rel: &str, text: &str) -> Result<(), Failure> {
    output::write(&root.path, rel, text).map_err(|m| Failure::Fatal(m, 1))
}
