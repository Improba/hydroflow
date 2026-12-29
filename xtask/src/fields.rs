//! Formes élémentaires des champs : identifiants, chemins, empreintes, dates, énumérations.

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

pub fn not_empty(e: &mut Vec<String>, field: &str, value: &str) {
    if value.trim().is_empty() {
        e.push(format!("champ `{field}` vide : remplissez-le"));
    }
}

pub fn path_problem(p: &str) -> Option<&'static str> {
    if p.trim().is_empty() {
        Some("chemin vide")
    } else if p.starts_with('/')
        || p.contains('\\')
        || p.split('/').any(|s| s == ".." || s == "." || s.is_empty())
    {
        Some("donnez un chemin relatif à la racine du dépôt, avec des /, sans .. ni /. ni //")
    } else {
        None
    }
}

pub fn valid_id(id: &str) -> bool {
    let b = id.as_bytes();
    (3..=64).contains(&b.len())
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

pub fn valid_manifest_key(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || b"-_./".contains(&c))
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
    fn identifiants() {
        assert!(valid_id("a01-lac-au-repos-immerge"));
        assert!(!valid_id("A01") && !valid_id("-ab") && !valid_id("ab") && !valid_id("a_b-c"));
    }

    #[test]
    fn empreintes_et_chemins() {
        assert!(valid_sha256(&"a".repeat(64)) && !valid_sha256(&"A".repeat(64)));
        assert!(path_problem("docs/a.md").is_none());
        assert!(path_problem("/etc/a").is_some() && path_problem("a/../b").is_some());
    }

    #[test]
    fn classes_imposees() {
        assert_eq!(required_class("exact-invariant"), Some("non-negotiable"));
        assert_eq!(required_class("measurement"), Some("pre-registered"));
        assert_eq!(required_class("regression"), None);
    }
}
