//! `hazard/cells.bin`: one JSON line, then the blocks that were ever wet.
//! The layout is described in docs/contracts/hazard.md.

use std::io::{self, Write};

use hydroflow_engine::hazard::{BLOCK, columns};
use hydroflow_model::{contract::Version1, hydraulic::HydraulicStudy, study::Study};
use serde::{Deserialize, Serialize};

use super::HazardMaps;
use crate::{Error, Result};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Header {
    schema_version: Version1,
    nx: usize,
    ny: usize,
    block_cells: usize,
    dry_depth_m: f64,
    depth_thresholds_m: Vec<f64>,
    step_count: u64,
    elapsed_s: f64,
    stored_blocks: usize,
}

impl HazardMaps {
    fn header(&self) -> Header {
        Header {
            schema_version: Version1,
            nx: self.nx,
            ny: self.ny,
            block_cells: BLOCK,
            dry_depth_m: self.cells.dry_depth(),
            depth_thresholds_m: self.cells.thresholds().to_vec(),
            step_count: self.step,
            elapsed_s: self.time,
            stored_blocks: self.cells.stored().count(),
        }
    }

    pub fn write(&self, output: &mut dyn Write) -> io::Result<()> {
        serde_json::to_writer(&mut *output, &self.header())?;
        output.write_all(b"\n")?;
        let mut bytes = Vec::with_capacity(8 * BLOCK * columns(self.cells.thresholds().len()));
        for (index, block) in self.cells.stored() {
            bytes.clear();
            for value in block.values() {
                if value.is_infinite() {
                    return Err(io::Error::other("hazard value exceeds float64 range"));
                }
                bytes.extend_from_slice(&value.to_le_bytes());
            }
            output.write_all(&(index as u64).to_le_bytes())?;
            output.write_all(&bytes)?;
        }
        Ok(())
    }

    /// Read verified archive bytes back, checking them against their study.
    pub fn read(bytes: &[u8], study: &Study, hydraulic: &HydraulicStudy) -> Result<Self> {
        let invalid = |why: &str| Error::invalid(format!("invalid hazard file: {why}"));
        let mut maps =
            Self::new(study, hydraulic).ok_or_else(|| invalid("the study asks for no hazard"))?;
        let line = bytes
            .iter()
            .take(64 * 1024)
            .position(|&byte| byte == b'\n')
            .ok_or_else(|| invalid("no header line"))?;
        let header: Header = serde_json::from_slice(&bytes[..line])
            .map_err(|error| invalid(&format!("header: {error}")))?;
        maps.step = header.step_count;
        maps.time = header.elapsed_s;
        let mut rest = &bytes[line + 1..];
        let columns = columns(maps.cells.thresholds().len());
        let mut next = 0;
        while let Some((index, tail)) = rest.split_first_chunk::<8>() {
            let index = usize::try_from(u64::from_le_bytes(*index))
                .ok()
                .filter(|&index| index >= next && index < maps.cells.block_count())
                .ok_or_else(|| invalid("block order"))?;
            let (data, tail) = tail
                .split_at_checked(8 * columns * maps.cells.cells_in(index))
                .ok_or_else(|| invalid("truncated block"))?;
            let values = data
                .as_chunks::<8>()
                .0
                .iter()
                .map(|&value| f64::from_le_bytes(value))
                .collect();
            maps.cells.restore(index, values);
            next = index + 1;
            rest = tail;
        }
        if !rest.is_empty() {
            return Err(invalid("trailing bytes"));
        }
        if header != maps.header() {
            return Err(invalid("header differs from the study or the content"));
        }
        Ok(maps)
    }
}
