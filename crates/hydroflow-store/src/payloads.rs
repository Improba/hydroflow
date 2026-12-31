use std::{
    fs::{self, File},
    io::{self, Write},
    path::Path,
};

use crate::{Error, Result, inventory, staging::sync_directory};

pub(crate) struct Payload {
    pub directory: &'static str,
    pub name: &'static str,
    pub limit: u64,
}

pub(crate) const CHECKPOINT: Payload = Payload {
    directory: "checkpoints",
    name: "latest.bin",
    limit: 128 * 1024 * 1024,
};

pub(crate) const MAXIMA: Payload = Payload {
    directory: "diagnostics",
    name: "maxima.json",
    limit: 32 * 1024 * 1024,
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

    pub fn write(&self, root: &Path, bytes: &[u8]) -> Result<()> {
        self.check_size(bytes.len() as u64)?;
        let directory = root.join(self.directory);
        match fs::create_dir(&directory) {
            Ok(()) => (),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                inventory::check_directory(&directory)?;
            }
            Err(error) => return Err(error.into()),
        }
        let temporary = directory.join(".pending");
        let mut file = File::create_new(&temporary)?;
        let result = (|| {
            file.write_all(bytes)?;
            file.sync_all()?;
            drop(file);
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
