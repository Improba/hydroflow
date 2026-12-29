//! Evaluate the SPDX expressions admitted by the workspace licence policy.

use std::iter::Peekable;
use std::str::SplitWhitespace;

type Tokens<'a> = Peekable<SplitWhitespace<'a>>;

pub(super) fn check(expression: Option<&str>, allow: &[String]) -> Result<(), String> {
    let expression = expression
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .ok_or("missing SPDX licence declaration")?;
    // version_check and signal-hook still use Cargo's deprecated slash spelling for OR.
    let tokens = match expression {
        "MIT/Apache-2.0" | "Apache-2.0/MIT" => "MIT OR Apache-2.0",
        other => other,
    }
    .replace('(', " ( ")
    .replace(')', " ) ");
    let mut tokens = tokens.split_whitespace().peekable();
    let accepted = alternatives(&mut tokens, allow, 0)
        .map_err(|error| format!("licence `{expression}` rejected ({error})"))?;
    if tokens.next().is_some() {
        return Err(format!("malformed licence expression `{expression}`"));
    }
    if !accepted {
        return Err(format!("licence `{expression}` has no approved option"));
    }
    Ok(())
}

fn alternatives(tokens: &mut Tokens<'_>, allow: &[String], depth: usize) -> Result<bool, String> {
    let mut accepted = conjunction(tokens, allow, depth)?;
    while tokens.next_if_eq(&"OR").is_some() {
        accepted |= conjunction(tokens, allow, depth)?;
    }
    Ok(accepted)
}

fn conjunction(tokens: &mut Tokens<'_>, allow: &[String], depth: usize) -> Result<bool, String> {
    let mut accepted = term(tokens, allow, depth)?;
    while tokens.next_if_eq(&"AND").is_some() {
        accepted &= term(tokens, allow, depth)?;
    }
    Ok(accepted)
}

fn term(tokens: &mut Tokens<'_>, allow: &[String], depth: usize) -> Result<bool, String> {
    match tokens.next() {
        Some("(") if depth < 32 => {
            let accepted = alternatives(tokens, allow, depth + 1)?;
            if tokens.next_if_eq(&")").is_none() {
                return Err("unclosed parenthesis".into());
            }
            Ok(accepted)
        }
        // rustix and linux-raw-sys offer separate plain Apache and MIT
        // alternatives. The exception itself is not an approved choice.
        Some("Apache-2.0") if tokens.next_if_eq(&"WITH").is_some() => {
            if tokens.next_if_eq(&"LLVM-exception").is_none() {
                return Err("unsupported licence exception".into());
            }
            Ok(false)
        }
        Some(id) if allow.iter().any(|approved| approved == id) => Ok(true),
        // These alternatives may occur alongside a permitted MIT grant.
        // r-efi also offers MIT or Apache. Never select its LGPL option.
        Some("LGPL-2.1-or-later") => Ok(false),
        Some("Unlicense" | "0BSD" | "Zlib") => Ok(false),
        Some(id) => Err(format!("unapproved or unsupported term `{id}`")),
        None => Err("missing licence term".into()),
    }
}
