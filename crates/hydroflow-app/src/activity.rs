//! Local, study-scoped MCP activity stored outside immutable run inventories.
mod scope;

use std::{
    fs::File,
    io::{self, BufRead, BufReader, Read, Seek, SeekFrom, Write},
    path::Path,
};

use hydroflow_model::{
    contract::{SafeUint, Timestamp, Version1},
    manifest::Sha256,
};
use rustix::fs::{Mode, OFlags, fstat, mkdirat, open, openat};
use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize};

use crate::{Application, Error, Result, now};
pub(crate) use scope::read_bytes;
pub use scope::{ActivityScope, activity_studies};

const DIRECTORY: &str = ".study-activity";
const PAGE_SIZE: usize = 64;
const LINE_LIMIT: usize = 512;
pub(crate) const DIRECTORY_FLAGS: OFlags = OFlags::RDONLY
    .union(OFlags::DIRECTORY)
    .union(OFlags::NOFOLLOW)
    .union(OFlags::CLOEXEC);

#[derive(Clone, Copy, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ActivityTool {
    Validate,
    Estimate,
    Variant,
    Plan,
    Launch,
    Resume,
    ExportSeries,
    Cancel,
    Monitor,
    Inspect,
    ReadPlace,
    Compare,
    StudySummary,
    CampaignLaunch,
    CampaignResult,
}

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ActivityOutcome {
    Ok,
    Error,
}

#[derive(Debug, Deserialize, JsonSchema, Serialize)]
#[serde(deny_unknown_fields)]
struct ActivityRecord {
    schema_version: Version1,
    study_sha256: Sha256,
    recorded_at: Timestamp,
    tool: ActivityTool,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "ActivityTool")]
    planned_tool: Option<ActivityTool>,
    outcome: ActivityOutcome,
}

impl ActivityRecord {
    fn validate(&self, study: &Sha256) -> io::Result<()> {
        use ActivityTool::*;

        let tool_matches_plan = match (self.tool, self.planned_tool) {
            (Plan, Some(Launch | Resume | ExportSeries | Cancel | CampaignLaunch)) => true,
            (Plan, _) | (_, Some(_)) => false,
            (_, None) => true,
        };
        if &self.study_sha256 != study || !tool_matches_plan {
            return Err(invalid_record());
        }
        Ok(())
    }
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ActivityInput {
    study_sha256: Sha256,
    #[serde(default, deserialize_with = "present")]
    #[schemars(with = "SafeUint")]
    cursor: Option<SafeUint>,
}

#[derive(JsonSchema, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ActivityPage {
    study_sha256: Sha256,
    #[schemars(length(max = PAGE_SIZE))]
    entries: Vec<ActivityRecord>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "SafeUint")]
    next_cursor: Option<SafeUint>,
}

fn present<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    d: D,
) -> std::result::Result<Option<T>, D::Error> {
    T::deserialize(d).map(Some)
}

impl Application {
    pub fn record_activity(
        &self,
        study: &Sha256,
        tool: ActivityTool,
        planned_tool: Option<ActivityTool>,
        outcome: ActivityOutcome,
    ) -> Result<()> {
        let record = ActivityRecord {
            schema_version: Version1,
            study_sha256: study.clone(),
            recorded_at: now(),
            tool,
            planned_tool,
            outcome,
        };
        record.validate(study)?;
        let mut line = serde_json::to_vec(&record)?;
        line.push(b'\n');
        debug_assert!(line.len() <= LINE_LIMIT);

        let root =
            File::from(open(self.root(), DIRECTORY_FLAGS, Mode::empty()).map_err(io::Error::from)?);
        match mkdirat(&root, DIRECTORY, Mode::RWXU) {
            Ok(()) => (),
            Err(rustix::io::Errno::EXIST) => (),
            Err(why) => return Err(io::Error::from(why).into()),
        }
        let directory = directory_at(&root, DIRECTORY)?;
        let mut log = open_log(&directory, study, OFlags::RDWR | OFlags::CREATE)?;
        log.lock()?;
        let end = log.metadata()?.len();
        // Refuse to append to an incomplete record after a process died mid-write.
        check_offset(&mut log, end, end)?;
        if let Err(why) = log.write_all(&line).and_then(|()| log.sync_all()) {
            let _ = log.set_len(end);
            let _ = log.sync_all();
            return Err(why.into());
        }
        directory.sync_all()?;
        root.sync_all()?;
        Ok(())
    }

    pub fn study_activity(&self, input: ActivityInput) -> Result<ActivityPage> {
        let ActivityInput {
            study_sha256,
            cursor,
        } = input;
        let offset = cursor.map_or(0, SafeUint::get);
        let mut page = ActivityPage {
            study_sha256,
            entries: Vec::new(),
            next_cursor: None,
        };
        let log = directory_at_root(self.root())
            .and_then(|directory| open_log(&directory, &page.study_sha256, OFlags::RDONLY));
        let mut log = match log {
            Ok(log) => log,
            Err(why) if why.kind() == io::ErrorKind::NotFound && offset == 0 => return Ok(page),
            Err(why) if why.kind() == io::ErrorKind::NotFound => return Err(invalid_cursor()),
            Err(why) => return Err(why.into()),
        };
        log.lock_shared()?;
        let end = log.metadata()?.len();
        check_offset(&mut log, end, end)?;
        check_offset(&mut log, offset, end).map_err(|why| match why.kind() {
            io::ErrorKind::InvalidInput => invalid_cursor(),
            _ => why.into(),
        })?;
        let mut reader = BufReader::new(log);
        let mut position = offset;
        let mut line = Vec::new();
        while page.entries.len() < PAGE_SIZE && position < end {
            line.clear();
            let mut bounded = (&mut reader).take(LINE_LIMIT as u64);
            position += bounded.read_until(b'\n', &mut line)? as u64;
            if line.last() != Some(&b'\n') {
                return Err(invalid_record().into());
            }
            let entry: ActivityRecord =
                serde_json::from_slice(&line).map_err(|_| invalid_record())?;
            entry.validate(&page.study_sha256)?;
            page.entries.push(entry);
        }
        if position < end {
            page.next_cursor = Some(SafeUint::new(position)?);
        }
        Ok(page)
    }
}

fn directory_at_root(root: &Path) -> io::Result<File> {
    let root = File::from(open(root, DIRECTORY_FLAGS, Mode::empty())?);
    directory_at(&root, DIRECTORY)
}

pub(crate) fn directory_at(parent: &File, name: &str) -> io::Result<File> {
    Ok(File::from(openat(
        parent,
        name,
        DIRECTORY_FLAGS,
        Mode::empty(),
    )?))
}

fn open_log(directory: &File, study: &Sha256, access: OFlags) -> io::Result<File> {
    open_regular(directory, &format!("{}.jsonl", study.as_str()), access)
}

/// Open a regular file that has one name, never through a link.
pub(crate) fn open_regular(directory: &File, name: &str, access: OFlags) -> io::Result<File> {
    let flags = access | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
    let file = File::from(openat(directory, name, flags, Mode::RUSR | Mode::WUSR)?);
    if !file.metadata()?.is_file() || fstat(&file)?.st_nlink != 1 {
        return Err(invalid_record());
    }
    Ok(file)
}

fn check_offset(log: &mut File, offset: u64, end: u64) -> io::Result<()> {
    if offset > end {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    if offset == 0 {
        log.seek(SeekFrom::Start(0))?;
    } else {
        log.seek(SeekFrom::Start(offset - 1))?;
        let mut previous = [0];
        log.read_exact(&mut previous)?;
        if previous != [b'\n'] {
            return Err(io::ErrorKind::InvalidInput.into());
        }
    }
    Ok(())
}

fn invalid_cursor() -> Error {
    Error::invalid("Invalid study activity cursor. Start reading from the first page.")
}

fn invalid_record() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "Invalid study activity record")
}

#[cfg(test)]
mod tests;
