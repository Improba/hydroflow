use std::{
    fs::{self, File},
    io::{Read, Write},
    path::Path,
};

use flate2::{Compression, bufread::GzDecoder, write::GzEncoder};
use hydroflow_model::manifest::{FloatPrecision, Sha256};

use crate::{Error, Result, inventory};

pub(super) const GZIP_LEVEL: u32 = 6;

/// `gaps` allows NaN where there is no value.
pub(super) fn validate(
    values: &[f64],
    precision: FloatPrecision,
    name: &str,
    gaps: bool,
) -> Result<()> {
    for (index, &value) in values.iter().enumerate() {
        if gaps && value.is_nan() {
            continue;
        }
        if !value.is_finite() {
            return Err(Error::invalid(format!(
                "field {name} has a non-finite value at cell {index}"
            )));
        }
        if precision == FloatPrecision::F32 && f64::from(value as f32).to_bits() != value.to_bits()
        {
            return Err(Error::invalid(format!(
                "field {name} value at cell {index} cannot be stored exactly as float32"
            )));
        }
    }
    Ok(())
}

pub(super) fn write(path: &Path, values: &[f64], precision: FloatPrecision) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut raw = Vec::with_capacity(values.len() * sample_bytes(precision));
    match precision {
        FloatPrecision::F32 => {
            for &value in values {
                raw.extend_from_slice(&(value as f32).to_le_bytes());
            }
        }
        FloatPrecision::F64 => {
            for &value in values {
                raw.extend_from_slice(&value.to_le_bytes());
            }
        }
    }
    let mut encoder = GzEncoder::new(File::create(path)?, Compression::new(GZIP_LEVEL));
    encoder.write_all(&raw)?;
    encoder.finish()?;
    Ok(())
}

pub(super) fn read(path: &Path, size: u64, digest: &Sha256) -> Result<Vec<u8>> {
    let file = File::open(path)?;
    let metadata = file.metadata()?;
    if !metadata.is_file() || metadata.len() != size {
        return Err(Error::invalid(format!(
            "field chunk {} differs from its manifest entry",
            path.display()
        )));
    }
    let mut compressed = Vec::new();
    file.take(size + 1).read_to_end(&mut compressed)?;
    if compressed.len() as u64 != size || inventory::digest(&compressed) != *digest {
        return Err(Error::invalid(format!(
            "field chunk {} differs from its manifest entry",
            path.display()
        )));
    }
    Ok(compressed)
}

pub(super) fn decode(
    path: &Path,
    compressed: &[u8],
    cells: usize,
    precision: FloatPrecision,
    gaps: bool,
) -> Result<Vec<f64>> {
    let expected_bytes = cells * sample_bytes(precision);
    let mut decoder = GzDecoder::new(compressed);
    let mut raw = Vec::with_capacity(expected_bytes);
    decoder
        .by_ref()
        .take(expected_bytes as u64 + 1)
        .read_to_end(&mut raw)
        .map_err(|error| {
            Error::invalid(format!(
                "cannot decode field chunk {}: {error}",
                path.display()
            ))
        })?;
    if raw.len() != expected_bytes || !decoder.into_inner().is_empty() {
        return Err(Error::invalid(format!(
            "field chunk {} must contain exactly one gzip member with {expected_bytes} decoded bytes",
            path.display()
        )));
    }

    let values: Vec<f64> = match precision {
        FloatPrecision::F32 => raw
            .as_chunks::<4>()
            .0
            .iter()
            .map(|&bytes| f64::from(f32::from_le_bytes(bytes)))
            .collect(),
        FloatPrecision::F64 => raw
            .as_chunks::<8>()
            .0
            .iter()
            .map(|&bytes| f64::from_le_bytes(bytes))
            .collect(),
    };
    if (values.iter()).any(|value| !(value.is_finite() || gaps && value.is_nan())) {
        return Err(Error::invalid(format!(
            "field chunk {} contains a non-finite value",
            path.display()
        )));
    }
    Ok(values)
}

const fn sample_bytes(precision: FloatPrecision) -> usize {
    match precision {
        FloatPrecision::F32 => size_of::<f32>(),
        FloatPrecision::F64 => size_of::<f64>(),
    }
}
