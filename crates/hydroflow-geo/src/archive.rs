use std::io::{Cursor, Read};

use hydroflow_model::manifest::RelativePath;
use zip::{CompressionMethod, ZipArchive};

use crate::{MAX_INPUT_BYTES, TerrainError};

pub fn read_zip(input: &[u8]) -> Result<(Vec<u8>, RelativePath), TerrainError> {
    let directory = single_member_directory(input)?;
    let zip_error = |error| TerrainError::new(format!("terrain ZIP: {error}"));
    let mut archive = ZipArchive::new(Cursor::new(input)).map_err(zip_error)?;
    if archive.len() != 1 || archive.offset() != 0 || archive.central_directory_start() != directory
    {
        return Err(TerrainError::new(
            "terrain ZIP must contain exactly one member and start at byte zero",
        ));
    }
    let mut entry = archive.by_index(0).map_err(zip_error)?;
    if entry.header_start() != 0 {
        return Err(TerrainError::new(
            "terrain ZIP member must start at byte zero",
        ));
    }
    let local_name_length = input
        .get(..30)
        .map(|header| short(header, 26))
        .ok_or_else(|| TerrainError::new("terrain ZIP has an invalid local member header"))?;
    if input.get(30..30 + usize::from(local_name_length)) != Some(entry.name_raw()) {
        return Err(TerrainError::new(
            "terrain ZIP local member path differs from its directory entry",
        ));
    }
    let remaining_before_directory = directory
        .checked_sub(entry.data_start())
        .and_then(|remaining| remaining.checked_sub(entry.compressed_size()));
    if !matches!(remaining_before_directory, Some(0 | 12 | 16)) {
        return Err(TerrainError::new(
            "terrain ZIP has data outside its one member",
        ));
    }
    let member = std::str::from_utf8(entry.name_raw())
        .ok()
        .and_then(|name| RelativePath::new(name).ok())
        .filter(|path| path.as_str() == entry.name())
        .ok_or_else(|| TerrainError::new("terrain ZIP member must have a safe relative path"))?;
    if !entry.is_file()
        || entry
            .unix_mode()
            .is_some_and(|mode| !matches!(mode & 0o170000, 0 | 0o100000))
    {
        return Err(TerrainError::new(
            "terrain ZIP member must be a regular file",
        ));
    }
    if !matches!(
        entry.compression(),
        CompressionMethod::Stored | CompressionMethod::Deflated
    ) {
        return Err(TerrainError::new(
            "terrain ZIP member compression must be stored or deflate",
        ));
    }
    let size = entry.size();
    let limit_error = || {
        TerrainError::new(format!(
            "terrain ZIP member exceeds {MAX_INPUT_BYTES} decompressed bytes"
        ))
    };
    if size > MAX_INPUT_BYTES as u64 {
        return Err(limit_error());
    }
    let mut bytes = Vec::new();
    (&mut entry)
        .take(size + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| TerrainError::new(format!("terrain ZIP member: {error}")))?;
    if bytes.len() > MAX_INPUT_BYTES {
        return Err(limit_error());
    }
    if bytes.len() as u64 != size {
        return Err(TerrainError::new(
            "terrain ZIP member size differs from its directory entry",
        ));
    }
    Ok((bytes, member))
}

/// Bound the ZIP parser to one central directory entry before it allocates an
/// entry table. ZIP64 and split archives are outside this single-file profile.
fn single_member_directory(input: &[u8]) -> Result<u64, TerrainError> {
    const END_SIGNATURE: &[u8] = b"PK\x05\x06";
    const END_HEADER_BYTES: usize = 22;
    const DIRECTORY_HEADER_BYTES: usize = 46;
    let invalid =
        || TerrainError::new("terrain ZIP must have a single-disk directory with one member");
    let search_start = input
        .len()
        .saturating_sub(END_HEADER_BYTES + usize::from(u16::MAX));
    let (end_offset, record) = input[search_start..]
        .windows(END_HEADER_BYTES)
        .enumerate()
        .rev()
        .find_map(|(offset, window)| {
            let end_offset = search_start + offset;
            let comment_length = usize::from(short(window, 20));
            (window.starts_with(END_SIGNATURE)
                && end_offset + END_HEADER_BYTES + comment_length == input.len())
            .then_some((end_offset, window))
        })
        .ok_or_else(invalid)?;
    if record[4..12] != [0, 0, 0, 0, 1, 0, 1, 0] {
        return Err(invalid());
    }
    let directory_length = word(record, 12) as usize;
    let directory_offset = word(record, 16) as usize;
    let directory = input
        .get(directory_offset..end_offset)
        .filter(|data| {
            data.len() >= DIRECTORY_HEADER_BYTES
                && data.len() == directory_length
                && data.starts_with(b"PK\x01\x02")
        })
        .ok_or_else(invalid)?;
    let entry_length = DIRECTORY_HEADER_BYTES
        + usize::from(short(directory, 28))
        + usize::from(short(directory, 30))
        + usize::from(short(directory, 32));
    if entry_length != directory.len() {
        return Err(invalid());
    }
    Ok(directory_offset as u64)
}

fn short(bytes: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes([bytes[offset], bytes[offset + 1]])
}

fn word(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ])
}
