use std::io::{self, Write};

use super::{ArchiveWriter, RunArchive};
use crate::{Result, payloads::HAZARD};

impl ArchiveWriter {
    /// Writes the hazard accumulators in the staging directory.
    pub fn write_hazard_with(
        &mut self,
        write: impl FnOnce(&mut dyn Write) -> io::Result<()>,
    ) -> Result<()> {
        let mut bytes = Vec::new();
        let result = write(&mut bytes)
            .map_err(Into::into)
            .and_then(|()| HAZARD.write(self.staging.path(), &bytes));
        self.record_write(result)
    }
}

impl RunArchive {
    /// Reads the hazard accumulators, checking their current bytes against the manifest.
    pub fn read_hazard(&self) -> Result<Vec<u8>> {
        self.read_artefact(&HAZARD.path())
    }
}
