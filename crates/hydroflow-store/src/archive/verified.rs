use std::{
    fs::File,
    io::{self, BufRead, BufReader, Read, Take, Write},
    path::Path,
};

use hydroflow_model::{
    manifest::{RelativePath, RunArtefact, RunManifest},
    study::Study,
};
use serde::de::IgnoredAny;
use sha2::{Digest, Sha256 as Hasher};

use crate::{EVENTS, Error, Result, RunArchive, SERIES, STUDY, SeriesSample, inventory, records};

impl RunArchive {
    /// Stream one listed file into a private destination and check its digest
    /// as it is copied. The caller must discard the output if verification fails.
    pub fn copy_artefact(&self, path: &RelativePath, mut output: impl Write) -> Result<()> {
        let mut verified = Verified::open(self.path(), self.manifest(), path.as_str())?;
        io::copy(&mut verified, &mut output)?;
        verified.finish()
    }

    /// Visit rows using one input line at a time. Discard effects of the
    /// callback on failure, since the digest is checked after the final row.
    pub fn visit_series(
        &self,
        mut visit: impl FnMut(SeriesSample) -> io::Result<()>,
    ) -> Result<()> {
        let mut reader = self.reader(SERIES)?;
        let mut header = vec![0; records::SERIES_HEADER.len()];
        reader.read_exact(&mut header)?;
        records::series_rows(&header)?;
        visit_lines(reader, |index, line| {
            let sample = records::decode_sample(line).map_err(|error| {
                Error::invalid(format!("series.csv line {}: {error}", index + 2))
            })?;
            Ok(visit(sample)?)
        })
    }

    pub(super) fn verify_events(&self) -> Result<()> {
        visit_lines(self.reader(EVENTS)?, |index, line| {
            if !line.trim_start().starts_with('{') {
                return Err(Error::invalid(format!(
                    "events.jsonl line {} must be a JSON object",
                    index + 1
                )));
            }
            serde_json::from_str::<IgnoredAny>(line).map_err(|error| {
                Error::invalid(format!("events.jsonl line {}: {error}", index + 1))
            })?;
            Ok(())
        })
    }

    fn reader<'a>(&'a self, path: &str) -> Result<BufReader<Verified<'a>>> {
        Ok(BufReader::new(Verified::open(
            self.path(),
            self.manifest(),
            path,
        )?))
    }
}

pub(super) fn deserialize_study(root: &Path, manifest: &RunManifest) -> Result<Study> {
    // Parsing from memory takes half as long as from a reader on a large grid.
    let mut reader = Verified::open(root, manifest, STUDY)?;
    let mut bytes = Vec::with_capacity(reader.expected.size_bytes.get() as usize);
    reader.read_to_end(&mut bytes)?;
    reader.finish()?;
    Ok(serde_json::from_slice(&bytes)?)
}

fn visit_lines(
    mut reader: BufReader<Verified<'_>>,
    mut visit: impl FnMut(usize, &str) -> Result<()>,
) -> Result<()> {
    let mut line = String::new();
    let mut index = 0;
    while reader.read_line(&mut line)? != 0 {
        let text = line
            .strip_suffix('\n')
            .ok_or_else(|| Error::invalid("incomplete archive record line"))?;
        visit(index, text.strip_suffix('\r').unwrap_or(text))?;
        line.clear();
        index += 1;
    }
    reader.into_inner().finish()
}

struct Verified<'a> {
    expected: &'a RunArtefact,
    reader: Take<File>,
    hash: Hasher,
}

impl<'a> Verified<'a> {
    fn open(root: &Path, manifest: &'a RunManifest, name: &str) -> Result<Self> {
        let entries = &manifest.artefacts;
        let index = entries
            .binary_search_by(|entry| entry.path.as_str().cmp(name))
            .map_err(|_| Error::invalid(format!("unlisted archive artefact {name}")))?;
        let expected = &entries[index];
        let path = root.join(name);
        inventory::check_file_under(root, &path)?;
        let file = File::open(path)?;
        let metadata = file.metadata()?;
        if !metadata.is_file() || metadata.len() != expected.size_bytes.get() {
            return Err(mismatch(expected));
        }
        Ok(Self {
            expected,
            reader: file.take(expected.size_bytes.get() + 1),
            hash: Hasher::new(),
        })
    }

    fn finish(self) -> Result<()> {
        if self.reader.limit() != 1
            || inventory::digest_hex(self.hash.finalize()) != self.expected.sha256
        {
            return Err(mismatch(self.expected));
        }
        Ok(())
    }
}

impl Read for Verified<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let length = self.reader.read(buffer)?;
        self.hash.update(&buffer[..length]);
        Ok(length)
    }
}

fn mismatch(expected: &RunArtefact) -> Error {
    Error::invalid(format!(
        "artefact integrity check failed for {}",
        expected.path.as_str()
    ))
}
