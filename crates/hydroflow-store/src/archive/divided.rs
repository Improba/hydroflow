use super::ArchiveWriter;
use crate::{FieldFrame, Result};

impl ArchiveWriter {
    /// As [`Self::append_frame`], with the water level of each divided study cell and NaN
    /// elsewhere. Required when the study stores it.
    pub fn append_divided_frame(
        &mut self,
        frame: FieldFrame<'_>,
        level: Option<&[f64]>,
    ) -> Result<()> {
        let result = self.write_frame(frame, level);
        self.record_write(result)
    }
}
