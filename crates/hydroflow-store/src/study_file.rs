//! Resolved study bytes and their digest, streamed so that a large grid needs
//! no copy of the encoded document in memory.

use std::io::{self, BufWriter, Write};

use hydroflow_model::{manifest::Sha256, study::Study};
use sha2::{Digest, Sha256 as Hasher};

use crate::{Result, inventory};

const BUFFER: usize = 64 * 1024;

/// Hashes the same resolved-study bytes that a new archive will store.
pub fn resolved_study_sha256(study: &Study) -> Result<Sha256> {
    study.validate()?;
    encode(study, io::sink())
}

/// Encodes the resolved study exactly as stored in a run archive.
pub fn resolved_study_bytes(study: &Study) -> Result<Vec<u8>> {
    study.validate()?;
    let mut bytes = Vec::new();
    encode(study, &mut bytes)?;
    Ok(bytes)
}

/// Writes the stored bytes of a validated study and returns their digest.
pub(crate) fn encode(study: &Study, output: impl Write) -> Result<Sha256> {
    let mut writer = BufWriter::with_capacity(
        BUFFER,
        Hashing {
            output,
            hash: Hasher::new(),
        },
    );
    serde_json::to_writer_pretty(&mut writer, study)?;
    writer.write_all(b"\n")?;
    let hashing = writer
        .into_inner()
        .map_err(io::IntoInnerError::into_error)?;
    Ok(inventory::digest_hex(hashing.hash.finalize()))
}

struct Hashing<W> {
    output: W,
    hash: Hasher,
}

impl<W: Write> Write for Hashing<W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let length = self.output.write(bytes)?;
        self.hash.update(&bytes[..length]);
        Ok(length)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.output.flush()
    }
}
