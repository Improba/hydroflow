//! Formes élémentaires des champs : identifiants, chemins, empreintes, dates, énumérations.
//!
//! Les formes sont canoniques et strictes : une seule écriture est acceptée pour une
//! même valeur, et le message d'erreur la donne.

/// Forme canonique d'un chemin, rappelée dans les messages.
pub const PATH_FORM: &str = "forme canonique : chemin relatif depuis la racine du dépôt, \
     séparateur /, sans / initial, sans ./ ni .. ni //";
/// Forme canonique d'une empreinte, rappelée dans les messages.
pub const SHA_FORM: &str = "forme canonique : 64 caractères hexadécimaux en minuscules";

/// Classe imposée par la famille, ou `None` si les deux classes sont permises.
pub fn required_class(family: &str) -> Option<&'static str> {
    match family {
        "exact-invariant" | "convergence-order" => Some("non-negotiable"),
        "measurement" | "intercode-envelope" => Some("pre-registered"),
        _ => None,
    }
}

pub fn one_of(e: &mut Vec<String>, field: &str, value: &str, allowed: &[&str]) -> bool {
    let ok = allowed.contains(&value);
    if !ok {
        e.push(format!(
            "champ `{field}` : valeur « {value} » inconnue ; valeurs permises : {}",
            allowed.join(", ")
        ));
    }
    ok
}

/// Texte non vide et sur une seule ligne (il est rendu dans une cellule de tableau).
pub fn one_line(e: &mut Vec<String>, field: &str, value: &str) {
    if value.trim().is_empty() {
        e.push(format!("champ `{field}` vide : remplissez-le"));
    } else if value.contains(['\n', '\r']) {
        e.push(format!(
            "champ `{field}` sur plusieurs lignes : écrivez-le sur une seule ligne"
        ));
    }
}

pub fn path_problem(p: &str) -> Option<String> {
    let bad = p.is_empty()
        || p.starts_with('/')
        || p.contains('\\')
        || p.contains(['\n', '\r'])
        || p.split('/').any(|s| s == ".." || s == "." || s.is_empty());
    bad.then(|| format!("chemin « {p} » refusé ({PATH_FORM})"))
}

/// Identifiant de cas : `^[a-z0-9][a-z0-9-]{2,63}$`.
pub fn valid_id(id: &str) -> bool {
    id.len() >= 3 && valid_name(id)
}

/// Nom court : minuscules, chiffres et tirets, 64 caractères au plus, sans tiret initial.
pub fn valid_name(s: &str) -> bool {
    let b = s.as_bytes();
    (1..=64).contains(&b.len())
        && (b[0].is_ascii_lowercase() || b[0].is_ascii_digit())
        && b.iter()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'-')
}

pub fn valid_capability(s: &str) -> bool {
    !s.is_empty()
        && s.split('-').all(|p| {
            !p.is_empty()
                && p.bytes()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        })
}

/// Clé bibliographique : lettres, chiffres, `_`, `.`, `:` et `-`.
pub fn valid_source_key(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"_.:-".contains(&c))
}

/// Clé de `[setup]` : minuscule initiale, puis minuscules, chiffres et `_`.
pub fn valid_setup_key(s: &str) -> bool {
    let b = s.as_bytes();
    !b.is_empty()
        && b[0].is_ascii_lowercase()
        && b.iter()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'_')
}

pub fn valid_sha256(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Date AAAA-MM-JJ du calendrier grégorien.
pub fn valid_date(s: &str) -> bool {
    let p: Vec<&str> = s.split('-').collect();
    let digits = |x: &str, n: usize| x.len() == n && x.bytes().all(|c| c.is_ascii_digit());
    if p.len() != 3 || !digits(p[0], 4) || !digits(p[1], 2) || !digits(p[2], 2) {
        return false;
    }
    let (y, m, d): (u32, u32, u32) = (
        p[0].parse().unwrap(),
        p[1].parse().unwrap(),
        p[2].parse().unwrap(),
    );
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let last = match m {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    (1..=12).contains(&m) && (1..=last).contains(&d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates() {
        assert!(valid_date("2026-12-29") && valid_date("2024-02-29"));
        assert!(
            !valid_date("2026-02-29") && !valid_date("2026-13-01") && !valid_date("29/12/2026")
        );
    }

    #[test]
    fn identifiants_et_noms() {
        assert!(valid_id("a01-lac-au-repos-immerge"));
        assert!(!valid_id("A01") && !valid_id("-ab") && !valid_id("ab") && !valid_id("a_b-c"));
        assert!(valid_name("l1-depth") && !valid_name("hauteur|débit") && !valid_name(""));
        assert!(valid_setup_key("final_time_s") && !valid_setup_key("Final"));
        assert!(valid_source_key("delestre2013swashes") && !valid_source_key("a`b"));
    }

    #[test]
    fn empreintes_et_chemins_canoniques() {
        assert!(valid_sha256(&"a".repeat(64)) && !valid_sha256(&"A".repeat(64)));
        assert!(path_problem("docs/a.md").is_none());
        for bad in ["/etc/a", "a/../b", "./a", "a//b", "a\\b", ""] {
            let msg = path_problem(bad).expect(bad);
            assert!(msg.contains("forme canonique"), "{msg}");
        }
    }

    #[test]
    fn une_seule_ligne() {
        let mut e = Vec::new();
        one_line(&mut e, "title", "a\nb");
        one_line(&mut e, "title", " ");
        one_line(&mut e, "title", "ok");
        assert_eq!(e.len(), 2);
    }

    #[test]
    fn classes_imposees() {
        assert_eq!(required_class("exact-invariant"), Some("non-negotiable"));
        assert_eq!(required_class("measurement"), Some("pre-registered"));
        assert_eq!(required_class("regression"), None);
    }
}
