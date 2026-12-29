use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Serialize};

use crate::contract::ContractError;

macro_rules! contract_string {
    ($name:ident, $min:literal, $max:literal, $pattern:expr, $valid:expr, $error:literal) => {
        #[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
        #[serde(try_from = "String")]
        pub struct $name(String);

        impl $name {
            pub fn new(value: &str) -> Result<Self, ContractError> {
                if ($min..=$max).contains(&value.len()) && ($valid)(value) {
                    return Ok(Self(value.to_owned()));
                }
                Err(ContractError::new($error))
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl TryFrom<String> for $name {
            type Error = ContractError;

            fn try_from(value: String) -> Result<Self, Self::Error> {
                Self::new(&value)
            }
        }

        impl JsonSchema for $name {
            fn schema_name() -> std::borrow::Cow<'static, str> {
                stringify!($name).into()
            }

            fn json_schema(_: &mut SchemaGenerator) -> Schema {
                json_schema!({
                    "type": "string",
                    "minLength": $min,
                    "maxLength": $max,
                    "pattern": $pattern,
                })
            }
        }
    };
}

fn is_lower_hex(value: &str) -> bool {
    value
        .bytes()
        .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

contract_string!(
    Sha256,
    64,
    64,
    "^[0-9a-f]{64}$",
    is_lower_hex,
    "expected a lowercase 64-digit SHA-256 digest"
);

contract_string!(
    GitCommit,
    40,
    40,
    "^[0-9a-f]{40}$",
    is_lower_hex,
    "expected a lowercase 40-digit Git commit ID"
);

contract_string!(
    RunId,
    1,
    64,
    "^[a-z0-9]+(?:-[a-z0-9]+)*(?![\\s\\S])",
    |value: &str| value.split('-').all(|part| {
        !part.is_empty()
            && part
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
    }),
    "expected a run ID made of lowercase letters and digits separated by single hyphens"
);

// The segment expression excludes DOS device names, dot segments, trailing
// dots, and characters that can change the interpretation of a relative path.
const SEGMENT_PATTERN: &str = concat!(
    "(?!(?:[Cc][Oo][Nn]|[Pp][Rr][Nn]|[Aa][Uu][Xx]|[Nn][Uu][Ll]|",
    "[Cc][Oo][Mm][1-9]|[Ll][Pp][Tt][1-9])(?:[./]|(?![\\s\\S])))",
    "[A-Za-z0-9](?:[A-Za-z0-9._-]*[A-Za-z0-9_-])?",
);

fn is_portable_segment(segment: &str) -> bool {
    let stem = segment
        .split('.')
        .next()
        .unwrap_or_default()
        .to_ascii_uppercase();
    let reserved = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || matches!(
            stem.as_bytes(),
            [b'C', b'O', b'M', b'1'..=b'9'] | [b'L', b'P', b'T', b'1'..=b'9']
        );
    !reserved
        && segment
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_alphanumeric)
        && !segment.ends_with('.')
        && segment
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
}

contract_string!(
    RelativePath,
    1,
    240,
    format!("^{SEGMENT_PATTERN}(?:/{SEGMENT_PATTERN})*(?![\\s\\S])"),
    |value: &str| value.split('/').all(is_portable_segment),
    "expected a portable slash-separated relative path"
);
