use std::{
    fs::{self, File},
    io::{self, BufWriter, Read, Write},
    path::Path,
};

use hydroflow_engine::solver2d::{
    BoundaryBalance, Enriched, OpeningFlow, Workers, integrate_threaded_with_workers,
};
use hydroflow_model::study::MAX_THREADS;
use hydroflow_model::{
    contract::{Finite, Index, Positive},
    hydraulic::{HydraulicStudy, Stop},
    manifest::StructureFlow,
};
use rustix::fs::{Mode, OFlags};
use serde::Serialize;

use crate::{Error, Result, decode_json};

const MAX_STUDY_BYTES: u64 = 32 * 1024 * 1024;
const MAX_CELLS: usize = 240_000;
const MAX_TRACE_BYTES: u64 = 1024 * 1024 * 1024;

#[derive(Clone, Debug, Serialize)]
pub struct VerificationSummary {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requested_threads: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effective_threads: Option<usize>,
    pub steps: u64,
    pub elapsed_s: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub boundary_balance: Option<VerificationBalance>,
    /// Water through each opening of each structure.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub structures: Vec<StructureFlow>,
}

/// Volumes integrated from the applied face fluxes and first warning times.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct VerificationBalance {
    pub inflow_m3: f64,
    pub outflow_m3: f64,
    pub backflow_m3: f64,
    pub first_backflow_s: Option<f64>,
    pub first_approximate_outflow_s: Option<f64>,
    /// First time water left over a river level without obeying it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_loose_level_s: Option<f64>,
    /// First and last times when a river entered water shallower than its critical depth.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub torrential_inflow_s: Option<[f64; 2]>,
    /// First time water entered faster than its waves under a river level, with the staggered scheme.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_torrential_level_s: Option<f64>,
}

/// Solve an isolated hydraulic study and publish its complete binary64 trace.
pub fn verify_2d(study_path: &Path, output_dir: &Path) -> Result<VerificationSummary> {
    verify_2d_with_threads(study_path, output_dir, None)
}

/// Request explicit worker accounting without changing the original single-thread wire format.
pub fn verify_2d_with_threads(
    study_path: &Path,
    output_dir: &Path,
    threads: Option<usize>,
) -> Result<VerificationSummary> {
    verify_trace(study_path, output_dir, threads, false)
}

/// Retain the endpoints of one bounded interval, using the same solver.
pub fn verify_2d_final(study_path: &Path, output_dir: &Path) -> Result<VerificationSummary> {
    verify_trace(study_path, output_dir, None, true)
}

fn verify_trace(
    study_path: &Path,
    output_dir: &Path,
    threads: Option<usize>,
    endpoints: bool,
) -> Result<VerificationSummary> {
    if threads.is_some_and(|n| !(1..=MAX_THREADS as usize).contains(&n)) {
        return Err(Error::invalid(format!(
            "choose between 1 and {MAX_THREADS} threads"
        )));
    }
    let study = read_study(study_path)?;
    study.validate()?;
    let cells = study
        .nx
        .checked_mul(study.ny)
        .filter(|cells| *cells <= MAX_CELLS)
        .ok_or_else(|| Error::invalid(format!("verification permits at most {MAX_CELLS} cells")))?;
    let record_size = 16 + 24 * cells as u64;
    let max_records = MAX_TRACE_BYTES / record_size;
    if !endpoints
        && let Stop::Steps(steps) = study.stop
        && steps >= max_records
    {
        return Err(Error::invalid(trace_limit()));
    }

    fs::create_dir(output_dir)?;
    let partial = output_dir.join("trace.bin.part");
    let file = match File::create_new(&partial) {
        Ok(file) => file,
        Err(error) => {
            let _ = fs::remove_dir(output_dir);
            return Err(error.into());
        }
    };
    let result =
        write_trace(&study, cells, max_records, file, threads, endpoints).and_then(|summary| {
            fs::rename(&partial, output_dir.join("trace.bin"))?;
            Ok(summary)
        });
    if result.is_err() {
        let _ = fs::remove_file(&partial);
        let _ = fs::remove_dir(output_dir);
    }
    result
}

fn read_study(path: &Path) -> Result<HydraulicStudy> {
    // Nonblocking open lets us reject pipes without waiting for a writer.
    let flags = OFlags::RDONLY | OFlags::NONBLOCK | OFlags::CLOEXEC;
    let file = File::from(rustix::fs::open(path, flags, Mode::empty()).map_err(io::Error::from)?);
    let metadata = file.metadata()?;
    if !metadata.is_file() {
        return Err(Error::invalid("provide the study as a regular JSON file"));
    }
    let mut bytes = Vec::new();
    let size_error = || Error::invalid(format!("study JSON exceeds {MAX_STUDY_BYTES} bytes"));
    if metadata.len() > MAX_STUDY_BYTES {
        return Err(size_error());
    }
    file.take(MAX_STUDY_BYTES + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_STUDY_BYTES {
        return Err(size_error());
    }
    if !bytes.trim_ascii_start().starts_with(b"{") {
        return Err(Error::invalid("provide a JSON object with named fields"));
    }
    decode_json(&bytes)
}

fn write_trace(
    study: &HydraulicStudy,
    cells: usize,
    max_records: u64,
    file: File,
    requested: Option<usize>,
    endpoints: bool,
) -> Result<VerificationSummary> {
    let mut output = BufWriter::with_capacity(64 * 1024, file);
    let mut record = vec![0_u8; 16 + 24 * cells];
    let mut last: Option<VerificationSummary> = None;
    let mut balance = BoundaryBalance::default();
    let mut flows: Vec<OpeningFlow> = Vec::new();
    let effective = integrate_threaded_with_workers(
        study,
        None,
        None,
        requested.unwrap_or(1),
        |index, elapsed_s, [h, qx, qy], volumes, extra: Enriched<'_>, _: &Workers<'_>| {
            if !endpoints && index >= max_records {
                return Err(trace_limit());
            }
            let expected = last.as_ref().map_or(0, |previous| previous.steps + 1);
            let valid_time = last
                .as_ref()
                .map_or(elapsed_s == 0.0, |previous| elapsed_s > previous.elapsed_s);
            if index != expected || !elapsed_s.is_finite() || !valid_time {
                return Err(format!(
                    "invalid index or elapsed time for trace record {index}"
                ));
            }
            if [h, qx, qy].iter().any(|field| field.len() != cells) {
                return Err(format!("incorrect array length for trace record {index}"));
            }
            let finished = match study.stop {
                Stop::Steps(count) => index == count,
                Stop::Time(target) => elapsed_s == target,
            };
            if !endpoints || index == 0 || finished {
                encode_record(&mut record, index, elapsed_s, [h, qx, qy]);
                output
                    .write_all(&record)
                    .map_err(|error| format!("write trace record {index}: {error}"))?;
            }
            last = Some(VerificationSummary {
                requested_threads: requested,
                effective_threads: None,
                steps: index,
                boundary_balance: None,
                structures: Vec::new(),
                elapsed_s,
            });
            balance = volumes;
            if finished {
                flows = extra.opening_flows().to_vec();
            }
            Ok(true)
        },
    )
    .map_err(io::Error::other)?;

    let mut last = last
        .filter(|summary| match study.stop {
            Stop::Steps(steps) => summary.steps == steps,
            Stop::Time(time) => summary.elapsed_s == time,
        })
        .ok_or_else(|| io::Error::other("trace ended before the requested stop"))?;
    if effective != requested.unwrap_or(1) {
        return Err(Error::invalid("solver returned an unexpected worker count"));
    }
    last.effective_threads = requested.map(|_| effective);
    if study.boundaries.is_some() {
        last.boundary_balance = Some(VerificationBalance {
            inflow_m3: balance.inflow_m3,
            outflow_m3: balance.outflow_m3,
            backflow_m3: balance.backflow_m3,
            first_backflow_s: balance.first_backflow_s,
            first_approximate_outflow_s: balance.first_approximate_outflow_s,
            first_loose_level_s: balance.first_loose_level_s,
            torrential_inflow_s: balance.torrential_inflow_s,
            first_torrential_level_s: balance.first_torrential_level_s,
        });
    }
    last.structures = structure_flows(study, &flows)?;
    output.flush()?;
    output.get_ref().sync_all()?;
    Ok(last)
}

/// Name the water through each opening. Both lists follow the order of the study.
pub(crate) fn structure_flows(
    study: &HydraulicStudy,
    flows: &[OpeningFlow],
) -> Result<Vec<StructureFlow>> {
    let openings = (study.structures.iter())
        .flat_map(|structure| (0..structure.openings.len()).map(move |k| (&structure.id, k)));
    openings
        .zip(flows)
        .map(|((id, k), flow)| {
            Ok(StructureFlow {
                structure: id.clone(),
                opening: Index::new(k as u32)?,
                width_m: Positive::new(flow.width_m)?,
                discharge_m3_s: Finite::new(flow.discharge_m3_s)?,
                volume_m3: Finite::new(flow.volume_m3)?,
                peak_m3_s: Finite::new(flow.peak_m3_s)?,
                peak_time_s: flow.peak_time_s.map(Finite::new).transpose()?,
            })
        })
        .collect()
}

// Encode a complete row of the time history before calling the buffered writer.
fn encode_record(record: &mut [u8], index: u64, elapsed_s: f64, fields: [&[f64]; 3]) {
    record[..8].copy_from_slice(&index.to_le_bytes());
    record[8..16].copy_from_slice(&elapsed_s.to_le_bytes());
    let mut remaining = &mut record[16..];
    for field in fields {
        let (bytes, tail) = remaining.split_at_mut(field.len() * 8);
        for (dst, value) in bytes.chunks_exact_mut(8).zip(field) {
            dst.copy_from_slice(&value.to_le_bytes());
        }
        remaining = tail;
    }
}

fn trace_limit() -> String {
    format!("trace exceeds the {MAX_TRACE_BYTES}-byte verification limit")
}
