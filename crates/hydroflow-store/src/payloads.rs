use std::{
    fs::{self, File},
    io::{self, BufWriter, Write},
    path::Path,
};

use hydroflow_model::{hydraulic::MAX_STEPS, study::MAX_HYDRAULIC_CELLS};

use crate::{Error, Result, inventory, staging::sync_directory};

pub(crate) struct Payload {
    pub directory: &'static str,
    pub name: &'static str,
    pub limit: u64,
}

pub(crate) const CHECKPOINT: Payload = Payload {
    directory: "checkpoints",
    name: "latest.bin",
    // Each number takes at most 25 bytes of JSON. A cell has nine numbers and
    // two flags, and a one-cell-wide grid has two corners per cell. A divided grid adds
    // up to eight numbers per fine cell.
    limit: 464 * MAX_HYDRAULIC_CELLS + 25 * MAX_STEPS + 64 * 1024,
};

pub(crate) const MAXIMA: Payload = Payload {
    directory: "diagnostics",
    name: "maxima.json",
    // Two numbers per cell of the study and two per fine cell.
    limit: 4 * 25 * MAX_HYDRAULIC_CELLS + 1024,
};

/// Room for eight thresholds in every cell of a four-million-cell grid.
pub(crate) const HAZARD: Payload = Payload {
    directory: "hazard",
    name: "cells.bin",
    limit: 1024 * 1024 * 1024,
};

impl Payload {
    pub fn path(&self) -> String {
        format!("{}/{}", self.directory, self.name)
    }

    pub fn check_size(&self, size: u64) -> Result<()> {
        if size > self.limit {
            return Err(Error::invalid(format!(
                "archive payload {} exceeds {} bytes",
                self.path(),
                self.limit
            )));
        }
        Ok(())
    }

    pub fn write(
        &self,
        root: &Path,
        write: impl FnOnce(&mut dyn Write) -> io::Result<()>,
    ) -> Result<()> {
        let directory = root.join(self.directory);
        match fs::create_dir(&directory) {
            Ok(()) => (),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                inventory::check_directory(&directory)?;
            }
            Err(error) => return Err(error.into()),
        }
        let temporary = directory.join(".pending");
        let mut output = BufWriter::with_capacity(
            64 * 1024,
            Bounded {
                file: File::create_new(&temporary)?,
                size: 0,
                limit: self.limit,
            },
        );
        let result = (|| {
            let written = write(&mut output).and_then(|()| output.flush());
            let Bounded { file, size, .. } = output.get_ref();
            self.check_size(*size)?;
            written?;
            file.sync_all()?;
            fs::rename(&temporary, directory.join(self.name))?;
            sync_directory(&directory)?;
            sync_directory(root)?;
            if let Some(parent) = root.parent() {
                sync_directory(parent)?;
            }
            Ok(())
        })();
        if result.is_err() {
            let _ = fs::remove_file(temporary);
            // An empty directory would block publication of the failed run.
            let _ = fs::remove_dir(directory);
        }
        result
    }

    pub fn discard(&self, root: &Path) -> Result<()> {
        let directory = root.join(self.directory);
        match fs::symlink_metadata(&directory) {
            Ok(metadata) if metadata.is_dir() => {
                fs::remove_file(directory.join(self.name))?;
                fs::remove_dir(directory)?;
            }
            Ok(_) => {
                return Err(Error::invalid(format!(
                    "expected a directory at {}",
                    directory.display()
                )));
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => (),
            Err(error) => return Err(error.into()),
        }
        Ok(())
    }
}

/// Stops at the first write past the limit, keeping the size it would have reached.
struct Bounded {
    file: File,
    size: u64,
    limit: u64,
}

impl Write for Bounded {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.size += bytes.len() as u64;
        if self.size > self.limit {
            return Err(io::ErrorKind::FileTooLarge.into());
        }
        self.file.write_all(bytes)?;
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.file.flush()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_oversized_payload_leaves_the_previous_one_or_no_directory() {
        let root = std::env::temp_dir().join(format!("hydroflow-payload-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let small = Payload {
            directory: "small",
            name: "data",
            limit: 4,
        };
        let refused = |root| {
            let error = small.write(root, |output| output.write_all(b"12345"));
            assert!(error.unwrap_err().to_string().contains("exceeds 4 bytes"));
        };
        refused(&root);
        assert!(!root.join("small").exists());
        small
            .write(&root, |output| output.write_all(b"1234"))
            .unwrap();
        refused(&root);
        assert_eq!(fs::read(root.join("small/data")).unwrap(), b"1234");
        assert_eq!(fs::read_dir(root.join("small")).unwrap().count(), 1);
        fs::remove_dir_all(root).unwrap();
    }
}
