//! Shared value constraints at every document boundary.

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};
use std::borrow::Cow;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContractError(String);

impl ContractError {
    pub fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

impl fmt::Display for ContractError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ContractError {}

pub(crate) fn present<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    T::deserialize(deserializer).map(Some)
}

macro_rules! schema {
    ($name:ident, $schema:expr) => {
        impl JsonSchema for $name {
            fn schema_name() -> Cow<'static, str> {
                stringify!($name).into()
            }
            fn json_schema(_: &mut SchemaGenerator) -> Schema {
                $schema
            }
        }
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Version1;

impl Serialize for Version1 {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u32(1)
    }
}

impl<'de> Deserialize<'de> for Version1 {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let version = u64::deserialize(deserializer)?;
        if version != 1 {
            return Err(D::Error::custom(format!(
                "unsupported schema_version {version}, expected 1"
            )));
        }
        Ok(Self)
    }
}

schema!(Version1, json_schema!({"type": "integer", "const": 1}));

macro_rules! number {
    ($name:ident, $inner:ty, $valid:expr, $message:expr, $schema:expr) => {
        #[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Serialize)]
        #[serde(transparent)]
        pub struct $name($inner);

        impl $name {
            pub fn new(value: $inner) -> Result<Self, ContractError> {
                if ($valid)(value) {
                    Ok(Self(value))
                } else {
                    Err(ContractError::new($message))
                }
            }

            pub const fn get(self) -> $inner {
                self.0
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                Self::new(<$inner>::deserialize(deserializer)?).map_err(D::Error::custom)
            }
        }

        schema!($name, $schema);
    };
}

pub const POSITIVE_COUNT: &str = "expected a positive count";
pub const POSITIVE_NUMBER: &str = "expected a positive finite number";
pub const LABEL_RULE: &str =
    "expected a nonblank label of at most 160 characters without control codes";
pub const MAX_SAFE_INTEGER: u64 = (1_u64 << 53) - 1;

number!(
    SafeUint,
    u64,
    |n| n <= MAX_SAFE_INTEGER,
    "integer exceeds 2^53 - 1",
    json_schema!({"type": "integer", "minimum": 0, "maximum": MAX_SAFE_INTEGER})
);
number!(
    Count,
    u32,
    |n| n > 0,
    POSITIVE_COUNT,
    json_schema!({"type": "integer", "minimum": 1, "maximum": u32::MAX})
);
number!(
    Index,
    u32,
    |_| true,
    "expected a nonnegative index",
    json_schema!({"type": "integer", "minimum": 0, "maximum": u32::MAX})
);
number!(
    Finite,
    f64,
    f64::is_finite,
    "expected a finite number",
    json_schema!({"type": "number", "minimum": f64::MIN, "maximum": f64::MAX})
);
number!(
    Positive,
    f64,
    |x: f64| x.is_finite() && x > 0.0,
    POSITIVE_NUMBER,
    json_schema!({"type": "number", "exclusiveMinimum": 0, "maximum": f64::MAX})
);

impl Eq for SafeUint {}
impl Eq for Count {}
impl Eq for Index {}

macro_rules! text {
    ($name:ident, $schema:expr) => {
        #[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize)]
        #[serde(transparent)]
        pub struct $name(String);

        impl $name {
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                Self::new(&String::deserialize(deserializer)?).map_err(D::Error::custom)
            }
        }

        schema!($name, $schema);
    };
}

text!(
    Label,
    json_schema!({
        "type": "string", "minLength": 1, "maxLength": 160,
        "pattern": r"^(?![\s\S]*[\x00-\x1f\x7f])(?=[\s\S]*\S)"
    })
);

impl Label {
    pub fn new(s: &str) -> Result<Self, ContractError> {
        if s.trim().is_empty() || s.chars().count() > 160 || s.bytes().any(|b| b.is_ascii_control())
        {
            return Err(ContractError::new(LABEL_RULE));
        }
        Ok(Self(s.to_owned()))
    }

    /// What a program tells a person, cut to fit. It never fails: no advice may stop a calculation.
    pub fn advice(s: &str) -> Self {
        let mut text: String = (s.chars().filter(|ch| !ch.is_ascii_control())).collect();
        if text.chars().count() > 160 {
            text = text.chars().take(159).chain(['…']).collect();
        }
        Self::new(&text).unwrap_or_else(|_| Self("No text.".into()))
    }
}

text!(
    SourceUrl,
    json_schema!({
        "type": "string", "minLength": 8, "maxLength": 2048,
        "pattern": r"^https?://(?=[^/?#])[!-~]+(?![\s\S])"
    })
);

impl SourceUrl {
    /// Record the source URL without making a network request.
    pub fn new(value: &str) -> Result<Self, ContractError> {
        let authority_and_path = value
            .strip_prefix("https://")
            .or_else(|| value.strip_prefix("http://"));
        if value.len() > 2048
            || !value.bytes().all(|byte| byte.is_ascii_graphic())
            || authority_and_path
                .is_none_or(|rest| rest.is_empty() || rest.starts_with(['/', '?', '#']))
        {
            return Err(ContractError::new(
                "expected an HTTP(S) source URL of at most 2048 ASCII characters",
            ));
        }
        Ok(Self(value.to_owned()))
    }
}

text!(
    Timestamp,
    json_schema!({
        "type": "string", "format": "date-time", "minLength": 20, "maxLength": 24,
        "pattern": r"^(?!0000)[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])T([01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9](\.[0-9]{3})?Z(?![\s\S])"
    })
);

impl Timestamp {
    /// UTC only. Normalize exact seconds to a millisecond representation
    /// so ordered timestamps compare chronologically across all adapters.
    pub fn new(s: &str) -> Result<Self, ContractError> {
        let invalid = || ContractError::new("expected a valid UTC time YYYY-MM-DDTHH:MM:SS[.sss]Z");
        let shape = match s.len() {
            20 => "0000-00-00T00:00:00Z",
            24 => "0000-00-00T00:00:00.000Z",
            _ => return Err(invalid()),
        };
        if !s.bytes().zip(shape.bytes()).all(|(byte, expected)| {
            if expected == b'0' {
                byte.is_ascii_digit()
            } else {
                byte == expected
            }
        }) {
            return Err(invalid());
        }
        let digits = |part: &str| part.parse::<u32>().map_err(|_| invalid());
        let year = digits(&s[..4])?;
        let leap =
            year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
        let days = match digits(&s[5..7])? {
            2 if leap => 29,
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            _ => return Err(invalid()),
        };
        if year == 0
            || !(1..=days).contains(&digits(&s[8..10])?)
            || digits(&s[11..13])? > 23
            || digits(&s[14..16])? > 59
            || digits(&s[17..19])? > 59
        {
            return Err(invalid());
        }
        Ok(Self(if s.len() == 20 {
            format!("{}.000Z", &s[..19])
        } else {
            s.to_owned()
        }))
    }
}
