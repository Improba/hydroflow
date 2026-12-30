//! Decode and verify the external CLI's little-endian binary64 trace.

use super::{Frame, Summary, Trace};
use crate::{fields::hex, fsguard};
use hydroflow_model::hydraulic::{HydraulicStudy, MAX_STEPS, Stop};
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{BufReader, ErrorKind, Read};
use std::path::Path;

const HEADER_BYTES: usize = 16;
const MAX_TRACE_BYTES: u64 = 1024 * 1024 * 1024;

pub(super) fn read(
    scratch: &Path,
    output_name: &str,
    study: &HydraulicStudy,
    summary: &Summary,
    max_steps: u64,
    mode: Trace,
    observe: impl FnMut(u64, f64, &Frame) -> Result<(), String>,
) -> Result<(Frame, String), String> {
    let relative = format!("{output_name}/trace.bin");
    let probe = fsguard::probe(scratch, &relative);
    if probe != fsguard::Probe::File {
        return Err(fsguard::explain(&relative, &probe));
    }
    let file = File::open(scratch.join(&relative))
        .map_err(|error| format!("open accepted-step trace: {error}"))?;
    if file.metadata().map_err(|error| error.to_string())?.len() > MAX_TRACE_BYTES {
        return Err(format!("trace exceeds {MAX_TRACE_BYTES} bytes"));
    }
    match mode {
        Trace::All(_) => decode(BufReader::new(file), study, summary, max_steps, observe),
        Trace::Endpoints => decode_records(
            BufReader::new(file),
            study,
            summary,
            max_steps,
            [0, summary.steps],
            observe,
        ),
    }
}

pub(super) fn decode(
    reader: impl Read,
    study: &HydraulicStudy,
    summary: &Summary,
    max_steps: u64,
    observe: impl FnMut(u64, f64, &Frame) -> Result<(), String>,
) -> Result<(Frame, String), String> {
    decode_records(
        reader,
        study,
        summary,
        max_steps,
        0..=summary.steps,
        observe,
    )
}

fn decode_records(
    mut reader: impl Read,
    study: &HydraulicStudy,
    summary: &Summary,
    max_steps: u64,
    steps: impl IntoIterator<Item = u64>,
    mut observe: impl FnMut(u64, f64, &Frame) -> Result<(), String>,
) -> Result<(Frame, String), String> {
    check_summary(study, summary, max_steps)?;
    let cells = study.h.len();
    let mut record = vec![0_u8; HEADER_BYTES + 24 * cells];
    let mut frame = Frame {
        h: vec![0.0; cells],
        qx: vec![0.0; cells],
        qy: vec![0.0; cells],
    };
    let mut digest = Sha256::new();
    let mut previous = 0.0;
    for step in steps {
        reader
            .read_exact(&mut record)
            .map_err(|error| format!("read complete trace record for step {step}: {error}"))?;
        digest.update(&record);
        let index = u64::from_le_bytes(record[..8].try_into().unwrap());
        if index != step {
            return Err(format!("expected trace step {step}, found {index}"));
        }
        let time = f64::from_le_bytes(record[8..HEADER_BYTES].try_into().unwrap());
        check_time(step, time, previous, summary)?;
        decode_frame(&record[HEADER_BYTES..], &mut frame, step)?;
        if step == 0 {
            check_initial(study, &frame)?;
        }
        observe(step, time, &frame).map_err(|error| format!("step {step}: {error}"))?;
        previous = time;
    }
    match reader.read_exact(&mut [0_u8; 1]) {
        Ok(()) => return Err("trailing bytes after final trace record".into()),
        Err(error) if error.kind() == ErrorKind::UnexpectedEof => (),
        Err(error) => return Err(format!("check trace EOF: {error}")),
    }
    Ok((frame, hex(&digest.finalize())))
}

fn check_summary(study: &HydraulicStudy, summary: &Summary, max_steps: u64) -> Result<(), String> {
    let max_steps = MAX_STEPS.min(max_steps);
    if !(1..=max_steps).contains(&summary.steps) {
        return Err(format!(
            "CLI reported {} accepted steps outside 1..={max_steps}",
            summary.steps
        ));
    }
    if !summary.elapsed_s.is_finite() || summary.elapsed_s <= 0.0 {
        return Err("CLI reported invalid elapsed time".into());
    }
    match study.stop {
        Stop::Steps(required) if summary.steps != required => Err(format!(
            "expected {required} steps, CLI reported {}",
            summary.steps
        )),
        Stop::Time(required) if summary.elapsed_s != required => Err(format!(
            "expected exact final time {required} s, CLI reported {} s",
            summary.elapsed_s
        )),
        _ => Ok(()),
    }
}

fn check_time(step: u64, time: f64, previous: f64, summary: &Summary) -> Result<(), String> {
    if step == 0 {
        return if time.to_bits() == 0 {
            Ok(())
        } else {
            Err("expected trace initialization at time 0".into())
        };
    }
    if !time.is_finite() || time <= previous {
        return Err(format!("step {step} has nonfinite or non-increasing time"));
    }
    if step == summary.steps && time != summary.elapsed_s {
        return Err(format!(
            "trace ended at {time} s, CLI reported {} s",
            summary.elapsed_s
        ));
    }
    if step < summary.steps && time >= summary.elapsed_s {
        return Err(format!(
            "step {step} reached or overshot the final time early"
        ));
    }
    Ok(())
}

fn decode_frame(bytes: &[u8], frame: &mut Frame, step: u64) -> Result<(), String> {
    let mut values = bytes.chunks_exact(8);
    for (name, field) in [
        ("h", &mut frame.h),
        ("qx", &mut frame.qx),
        ("qy", &mut frame.qy),
    ] {
        for (cell, slot) in field.iter_mut().enumerate() {
            let bytes = values.next().expect("record sized for all three fields");
            let value = f64::from_le_bytes(bytes.try_into().unwrap());
            if !value.is_finite() {
                return Err(format!("step {step} has nonfinite {name} at cell {cell}"));
            }
            *slot = value;
        }
    }
    Ok(())
}

fn check_initial(study: &HydraulicStudy, frame: &Frame) -> Result<(), String> {
    for (name, expected, actual, momentum) in [
        ("h", &study.h, &frame.h, false),
        ("qx", &study.qx, &frame.qx, true),
        ("qy", &study.qy, &frame.qy, true),
    ] {
        if expected.len() != actual.len() {
            return Err(format!("invalid initialization width for {name}"));
        }
        for (cell, (expected, actual)) in expected.iter().zip(actual).enumerate() {
            let expected = if momentum && study.h[cell] <= study.dry_depth {
                0.0
            } else {
                *expected
            };
            if expected.to_bits() != actual.to_bits() {
                return Err(format!(
                    "trace initialization differs for {name} at cell {cell}"
                ));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
