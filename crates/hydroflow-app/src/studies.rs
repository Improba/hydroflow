//! Finished studies of a run root, each in a file named by its resolved digest.
use std::fs::{self, File};
use std::io::{self, Write};
use std::{borrow::Cow, collections::BTreeMap, time::SystemTime};

use hydroflow_model::{
    manifest::Sha256,
    study::{MAX_HYDRAULIC_CELLS, Study},
};
use rustix::fs::{Dir, Mode, RenameFlags, mkdirat, open, renameat_with};
use rustix::io::Errno;
use schemars::JsonSchema;
use serde::de::IgnoredAny;

use crate::activity::{DIRECTORY_FLAGS, directory_at, read_bytes};
use crate::terrain::Temporary;
use crate::{Application, Error, Result, decode_json, resolved_study_sha256, validate_study};

const DIRECTORY: &str = ".studio-studies";
// Four binary64 values, a roughness zone and a mask per cell without spaces, plus what does not
// grow with the grid.
pub const MAX_SAVED_STUDY_BYTES: usize = 128 * MAX_HYDRAULIC_CELLS as usize + 32 * 1024 * 1024;

/// Every field of a study, or study_sha256 alone for a saved one.
#[derive(JsonSchema)]
#[schemars(deny_unknown_fields)]
#[allow(dead_code, reason = "a schema without `anyOf`, for MCP clients")]
pub(crate) struct SubmittedStudy {
    /// Digest of a saved study, given by draft_finish. Send it alone.
    #[schemars(default, with = "Sha256", skip_serializing_if = "Option::is_none")]
    study_sha256: Option<Sha256>,
    #[schemars(flatten)]
    study: Option<Study>,
}

impl Application {
    /// Put the saved study in place of its digest, before anything else reads the input.
    pub(crate) fn submitted<'a>(&self, bytes: &'a [u8]) -> Result<Cow<'a, [u8]>> {
        let fields: BTreeMap<String, IgnoredAny> =
            serde_json::from_slice(bytes).unwrap_or_default();
        if !fields.contains_key("study_sha256") {
            return Ok(bytes.into());
        }
        if fields.len() > 1 {
            let why = "Send the fields of a study or study_sha256 alone, not both.";
            return Err(Error::invalid(why));
        }
        let reference: BTreeMap<String, Sha256> = decode_json(bytes)?;
        let study = self.saved_study(&reference["study_sha256"])?;
        Ok(serde_json::to_vec(&study)?.into())
    }

    pub fn save_study(&self, bytes: &[u8]) -> Result<Sha256> {
        if bytes.len() > MAX_SAVED_STUDY_BYTES {
            return Err(Error::invalid(format!(
                "the saved study exceeds {MAX_SAVED_STUDY_BYTES} bytes"
            )));
        }
        let id = resolved_study_sha256(&validate_study(bytes)?)?;
        let (directory, name) = (self.folder(DIRECTORY)?, format!("{}.json", id.as_str()));
        match publish(&directory, &name, bytes, RenameFlags::NOREPLACE) {
            // A retry or a concurrent request can hold the same study.
            Err(Error::Io(why)) if why.kind() == io::ErrorKind::AlreadyExists => {
                self.saved_study(&id)?;
            }
            published => published?,
        }
        Ok(id)
    }

    pub fn saved_study(&self, id: &Sha256) -> Result<Study> {
        let (id_text, limit) = (id.as_str(), MAX_SAVED_STUDY_BYTES as u64);
        let directory = self.folder(DIRECTORY)?;
        let read = read_bytes(&directory, &format!("{id_text}.json"), limit);
        if matches!(&read, Err(why) if why.kind() == io::ErrorKind::NotFound) {
            return Err(Error::NotFound(format!("No saved study {id_text}.")));
        }
        (read.ok().and_then(|bytes| validate_study(&bytes).ok()))
            .filter(|study| resolved_study_sha256(study).is_ok_and(|found| found == *id))
            .ok_or_else(|| Error::Conflict(format!("Saved study {id_text} was changed on disk.")))
    }

    /// Time the file of a saved study was written, to read it again only after a change.
    pub fn saved_study_written(&self, id: &Sha256) -> Result<SystemTime> {
        let file = self
            .root()
            .join(DIRECTORY)
            .join(format!("{}.json", id.as_str()));
        Ok(fs::symlink_metadata(file)?.modified()?)
    }

    pub fn saved_studies(&self) -> Result<Vec<Sha256>> {
        let mut studies = Vec::new();
        for entry in Dir::read_from(self.folder(DIRECTORY)?).map_err(io::Error::from)? {
            let entry = entry.map_err(io::Error::from)?;
            let name = entry.file_name().to_str().ok();
            let stem = name.and_then(|name| name.strip_suffix(".json"));
            studies.extend(stem.and_then(|stem| Sha256::new(stem).ok()));
        }
        Ok(studies)
    }

    /// A folder of the run root, made on first use and never reached through a link.
    pub(crate) fn folder(&self, name: &str) -> io::Result<File> {
        let root = File::from(open(self.root(), DIRECTORY_FLAGS, Mode::empty())?);
        match mkdirat(&root, name, Mode::RWXU) {
            Ok(()) => root.sync_all()?,
            Err(Errno::EXIST) => (),
            Err(why) => return Err(why.into()),
        }
        directory_at(&root, name)
    }
}

/// Write a whole file or nothing. The flags say whether it can replace another.
pub(crate) fn publish(at: &File, name: &str, bytes: &[u8], flags: RenameFlags) -> Result<()> {
    let (temporary, mut file) = Temporary::create(at)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    renameat_with(at, temporary.name.as_str(), at, name, flags).map_err(io::Error::from)?;
    Ok(at.sync_all()?)
}
