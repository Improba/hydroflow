use std::io::{self, Write};

use super::{ArchiveWriter, RunArchive};
use crate::{Result, payloads::HAZARD};

impl ArchiveWriter {
    /// Writes the hazard accumulators in the staging directory.
    pub fn write_hazard_with(
        &mut self,
        write: impl FnOnce(&mut dyn Write) -> io::Result<()>,
    ) -> Result<()> {
        let result = HAZARD.write(self.staging.path(), write);
        self.record_write(result)
    }
}

impl RunArchive {
    /// Reads the hazard accumulators, checking their current bytes against the manifest.
    pub fn read_hazard(&self) -> Result<Vec<u8>> {
        self.read_artefact(&HAZARD.path())
    }
}
