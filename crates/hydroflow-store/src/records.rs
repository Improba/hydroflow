use std::io::Write;

use hydroflow_model::contract::Finite;
use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::{Error, Result};

pub(crate) const SERIES_HEADER: &str = "elapsed_s,name,value\n";

/// A named scalar sample at a simulation time measured from the study start.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SeriesSample {
    pub elapsed_s: u32,
    /// An ASCII identifier starting with a lowercase letter. Its other
    /// characters may be lowercase letters, digits or underscores.
    pub name: String,
    pub value: Finite,
}

pub(crate) fn encode_event(event: &impl Serialize) -> Result<Vec<u8>> {
    let mut value = serde_json::to_value(event)?;
    if !value.is_object() {
        return Err(Error::invalid("an archive event must be a JSON object"));
    }
    value.sort_all_objects();
    let mut bytes = serde_json::to_vec(&value)?;
    bytes.push(b'\n');
    Ok(bytes)
}

pub(crate) fn decode_events<T: DeserializeOwned>(bytes: &[u8]) -> Result<Vec<T>> {
    let mut events = Vec::new();
    for (index, line) in lines(bytes)?.enumerate() {
        let line = line.trim_start();
        if !line.starts_with('{') {
            return Err(Error::invalid(format!(
                "events.jsonl line {} must be a JSON object",
                index + 1
            )));
        }
        let event = serde_json::from_str(line)
            .map_err(|error| Error::invalid(format!("events.jsonl line {}: {error}", index + 1)))?;
        events.push(event);
    }
    Ok(events)
}

pub(crate) fn encode_sample(sample: &SeriesSample) -> Result<Vec<u8>> {
    validate_name(&sample.name)?;
    let mut bytes = Vec::new();
    writeln!(
        bytes,
        "{},{},{}",
        sample.elapsed_s,
        sample.name,
        sample.value.get()
    )?;
    Ok(bytes)
}

pub(crate) fn decode_series(bytes: &[u8]) -> Result<Vec<SeriesSample>> {
    lines(series_rows(bytes)?)?
        .enumerate()
        .map(|(index, line)| {
            decode_sample(line)
                .map_err(|error| Error::invalid(format!("series.csv line {}: {error}", index + 2)))
        })
        .collect()
}

pub(crate) fn series_rows(bytes: &[u8]) -> Result<&[u8]> {
    bytes
        .strip_prefix(SERIES_HEADER.as_bytes())
        .ok_or_else(|| Error::invalid("series.csv has an invalid or missing header"))
}

pub(crate) fn decode_sample(line: &str) -> Result<SeriesSample> {
    let mut columns = line.split(',');
    let (Some(time), Some(name), Some(value), None) = (
        columns.next(),
        columns.next(),
        columns.next(),
        columns.next(),
    ) else {
        return Err(Error::invalid("expected elapsed_s, name and value"));
    };
    validate_name(name)?;
    let elapsed_s = time
        .parse()
        .map_err(|_| Error::invalid("invalid elapsed_s"))?;
    let value = value.parse().map_err(|_| Error::invalid("invalid value"))?;
    Ok(SeriesSample {
        elapsed_s,
        name: name.to_owned(),
        value: Finite::new(value)?,
    })
}

fn validate_name(name: &str) -> Result<()> {
    let mut bytes = name.bytes();
    if !bytes.next().is_some_and(|byte| byte.is_ascii_lowercase())
        || !bytes.all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
    {
        return Err(Error::invalid(format!(
            "invalid series identifier {name:?}"
        )));
    }
    Ok(())
}

fn lines(bytes: &[u8]) -> Result<impl Iterator<Item = &str>> {
    let text = std::str::from_utf8(bytes).map_err(|_| Error::invalid("records must be UTF-8"))?;
    if !text.is_empty() && !text.ends_with('\n') {
        return Err(Error::invalid("incomplete archive record line"));
    }
    Ok(text.lines())
}
