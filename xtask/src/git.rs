//! Appels à git en sous-processus : racine du worktree, fichiers suivis, état de l'arbre.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

/// Lance `git <args>` dans `dir` et rend la sortie standard, ou une erreur en français.
pub fn run(dir: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .env("GIT_OPTIONAL_LOCKS", "0")
        .args(args)
        .current_dir(dir)
        .output()
        .map_err(|e| format!("git introuvable ({e}) : installez git, ou travaillez sur une archive avec --root <chemin> --no-git"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(format!("git {} a échoué : {}", args.join(" "), err.trim()));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Parmi `paths` (relatifs à la racine), ceux qui ne sont pas suivis par git.
pub fn untracked(root: &Path, paths: &BTreeSet<String>) -> Result<Vec<String>, String> {
    if paths.is_empty() {
        return Ok(Vec::new());
    }
    let mut args = vec![
        "ls-files".to_string(),
        "-z".into(),
        "--full-name".into(),
        "--".into(),
    ];
    args.extend(paths.iter().map(|p| format!(":(literal){p}")));
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let listed = run(root, &refs)?;
    let mut diff_args = vec![
        "diff",
        "--name-only",
        "--diff-filter=A",
        "--ita-invisible-in-index",
        "-z",
        "--",
    ];
    diff_args.extend_from_slice(&refs[4..]);
    let intent = run(root, &diff_args)?;
    let added_only_to_worktree: BTreeSet<&str> = intent.split_terminator('\0').collect();
    let tracked: BTreeSet<&str> = listed.split('\0').filter(|s| !s.is_empty()).collect();
    Ok(paths
        .iter()
        .filter(|p| !tracked.contains(p.as_str()) || added_only_to_worktree.contains(p.as_str()))
        .cloned()
        .collect())
}

/// Commit courant, ou `unknown`.
pub fn head(root: &Path) -> String {
    run(root, &["rev-parse", "HEAD"])
        .map(|s| s.trim().to_string())
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".to_string())
}

/// Vrai si l'arbre de travail porte des modifications, `None` si git ne répond pas.
pub fn dirty(root: &Path) -> Option<bool> {
    run(
        root,
        &[
            "status",
            "--porcelain=v1",
            "--untracked-files=all",
            "--ignore-submodules=none",
        ],
    )
    .ok()
    .map(|s| !s.trim().is_empty())
}
