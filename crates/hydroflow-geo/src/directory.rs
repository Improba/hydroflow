use crate::TerrainError;

/// Check the first directory before the TIFF decoder discards duplicate tags
/// or entries with an unknown field type.
pub fn validate(bytes: &[u8]) -> Result<(), TerrainError> {
    let invalid = || TerrainError::new("GeoTIFF has an invalid image directory");
    let (big_endian, big_tiff) = match bytes.get(..4) {
        Some(b"II\x2a\0") => (false, false),
        Some(b"MM\0\x2a") => (true, false),
        Some(b"II\x2b\0") => (false, true),
        Some(b"MM\0\x2b") => (true, true),
        _ => return Err(invalid()),
    };
    let (first_offset, header_size, count_size, entry_size) = if big_tiff {
        (8, 16, 8, 20)
    } else {
        (4, 8, 2, 12)
    };
    let address = bytes.get(first_offset..header_size).ok_or_else(invalid)?;
    let address = usize::try_from(integer(address, big_endian)).map_err(|_| invalid())?;
    if address < header_size {
        return Err(invalid());
    }
    let directory = bytes.get(address..).ok_or_else(invalid)?;
    let (count, entries) = directory.split_at_checked(count_size).ok_or_else(invalid)?;
    let count = u16::try_from(integer(count, big_endian)).map_err(|_| invalid())?;
    let entries = entries
        .get(..usize::from(count) * entry_size)
        .ok_or_else(invalid)?;
    let mut previous = None;
    for entry in entries.chunks_exact(entry_size) {
        let tag = integer(&entry[..2], big_endian);
        if previous.is_some_and(|earlier| tag <= earlier) {
            return Err(TerrainError::new(format!(
                "GeoTIFF image directory has duplicate or unordered tag {tag}"
            )));
        }
        previous = Some(tag);
        let field_type = integer(&entry[2..4], big_endian);
        let required = match tag {
            33550 | 33922 | 34264 | 34736 => 12, // DOUBLE
            34735 => 3,                          // SHORT
            34737 | 42113 => 2,                  // ASCII
            _ => continue,
        };
        if field_type != required {
            return Err(TerrainError::new(format!(
                "GeoTIFF tag {tag} has invalid TIFF field type {field_type}"
            )));
        }
    }
    Ok(())
}

fn integer(bytes: &[u8], big_endian: bool) -> u64 {
    let mut value = [0; 8];
    if big_endian {
        value[8 - bytes.len()..].copy_from_slice(bytes);
        u64::from_be_bytes(value)
    } else {
        value[..bytes.len()].copy_from_slice(bytes);
        u64::from_le_bytes(value)
    }
}
