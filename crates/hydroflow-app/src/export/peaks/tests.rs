use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

use hydroflow_model::{
    manifest::{FloatPrecision, RunManifest},
    study::Study,
};
use hydroflow_store::{ArchiveWriter, FieldFrame};

use super::*;

const DEPTH: [[f64; 6]; 3] = [
    [1.0, 0.0, 0.25e-6, 0.5, 0.0, 2.0],
    [2.0, 0.0, 1e-6, 0.125, 0.25, 1.0],
    [0.5, 0.0, 0.5e-6, 1.0, 1.0, 1.5],
];
const EAST: [[f64; 6]; 3] = [
    [-12.0, 0.0, 0.0, 3.0, 0.0, 0.0],
    [5.0, 0.0, 0.0, 0.0, -8.0, 0.0],
    [6.0, 0.0, 0.0, 8.0, -7.0, 4.0],
];
const NORTH: [[f64; 6]; 3] = [
    [5.0, 0.0, 0.0, 4.0, 0.0, 1.0],
    [-12.0, 0.0, 0.0, 5.0, 15.0, 2.0],
    [8.0, 0.0, 0.0, 15.0, 24.0, -3.0],
];
const FIELDS: [FieldName; 3] = [
    FieldName::Depth,
    FieldName::VelocityEast,
    FieldName::VelocityNorth,
];

struct Sandbox(PathBuf);

impl Sandbox {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        loop {
            let id = NEXT.fetch_add(1, Ordering::Relaxed);
            let path =
                std::env::temp_dir().join(format!("hydroflow-peaks-{}-{id}", std::process::id()));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("create test directory: {error}"),
            }
        }
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn archive(parent: &Path, fields: &[FieldName], frames: usize) -> RunArchive {
    let study: Study = serde_json::from_slice(include_bytes!(
        "../../../../hydroflow-model/examples/hydraulic.json"
    ))
    .unwrap();
    let mut study = study;
    study
        .outputs
        .fields
        .retain(|field| fields.contains(&field.name));
    let mut manifest: RunManifest = serde_json::from_slice(include_bytes!(
        "../../../../hydroflow-model/examples/manifest.json"
    ))
    .unwrap();
    manifest.model = study.model;
    if frames < DEPTH.len() {
        manifest.state = RunState::Interrupted;
        manifest.exit_code = None;
    }
    let mut writer =
        ArchiveWriter::new(parent, manifest.run_id.clone(), &study, FloatPrecision::F64).unwrap();

    for frame in 0..frames {
        let values = [
            (FieldName::Depth, DEPTH[frame].as_slice()),
            (FieldName::VelocityEast, EAST[frame].as_slice()),
            (FieldName::VelocityNorth, NORTH[frame].as_slice()),
        ];
        let values: Vec<_> = values
            .into_iter()
            .filter(|(name, _)| fields.contains(name))
            .collect();
        writer
            .append_frame(FieldFrame {
                elapsed_s: frame as u32 * 2,
                values: &values,
            })
            .unwrap();
    }
    // Diagnostic maxima cover a different quantity and set of instants.
    let diagnostic_maxima = serde_json::json!({
        "nx": 3,
        "ny": 2,
        "max_bed_step_ratio": [100, 0, 0, 100, 100, 100],
        "max_froude": [50, 0, 0, 50, 50, 50]
    });
    writer
        .write_maxima(&serde_json::to_vec(&diagnostic_maxima).unwrap())
        .unwrap();
    let published = writer.finish(manifest).unwrap();
    RunArchive::open(published.path()).unwrap()
}

#[test]
fn maxima_match_saved_fields_in_native_order() {
    let directory = Sandbox::new();
    let archive = archive(&directory.0, &FIELDS, 3);
    let depth = reduce_peak(&archive, PeakField::Depth).unwrap();
    let speed = reduce_peak(&archive, PeakField::Speed).unwrap();
    assert_eq!(depth.values, [2.0, 0.0, 1e-6, 1.0, 1.0, 2.0]);
    assert_eq!(speed.values, [13.0, 0.0, 0.0, 17.0, 25.0, 5.0]);
    use PeakCellState::{AllDry, Wet};
    assert_eq!(depth.states, [Wet, AllDry, AllDry, Wet, Wet, Wet]);
    assert_eq!(speed.states, depth.states);
    assert_eq!(depth.metadata.unit, FieldUnit::Metres);
    assert_eq!(speed.metadata.unit, FieldUnit::MetresPerSecond);
    assert_eq!(depth.metadata.grid, archive.study().domain.grid);
    assert_eq!(depth.metadata.dry_depth_m, Some(1e-6));
    assert_eq!(speed.metadata.frame_count, 3);
    assert_eq!(speed.metadata.expected_frame_count, 3);
    assert_eq!(speed.metadata.sampled_frame_count, 3);
    assert_eq!(speed.metadata.first_elapsed_s, Some(0));
    assert_eq!(speed.metadata.last_elapsed_s, Some(4));
    assert_eq!(speed.metadata.period_s, 2);
    assert_eq!(speed.metadata.quality, ResultQuality::Complete);
}

#[test]
fn incomplete_velocity_pair_yields_missing_speed_even_for_dry_cells() {
    let directory = Sandbox::new();
    let archive = archive(
        &directory.0,
        &[FieldName::Depth, FieldName::VelocityEast],
        3,
    );
    let speed = reduce_peak(&archive, PeakField::Speed).unwrap();
    assert_eq!(speed.values, [0.0; 6]);
    assert_eq!(speed.states, [PeakCellState::Missing; 6]);
    assert_eq!(speed.metadata.frame_count, 3);
    assert_eq!(speed.metadata.sampled_frame_count, 0);
    assert_eq!(speed.metadata.first_elapsed_s, None);
    assert_eq!(speed.metadata.last_elapsed_s, None);
    assert_eq!(speed.metadata.quality, ResultQuality::Complete);
}

#[test]
fn speed_without_depth_preserves_values_and_marks_wetness_unknown() {
    let directory = Sandbox::new();
    let archive = archive(&directory.0, &FIELDS[1..], 3);
    let speed = reduce_peak(&archive, PeakField::Speed).unwrap();
    assert_eq!(speed.values, [13.0, 0.0, 0.0, 17.0, 25.0, 5.0]);
    assert_eq!(speed.states, [PeakCellState::UnknownWetness; 6]);
    let depth = reduce_peak(&archive, PeakField::Depth).unwrap();
    assert_eq!(depth.states, [PeakCellState::Missing; 6]);
    assert_eq!(depth.metadata.sampled_frame_count, 0);
}

#[test]
fn truncated_archive_reports_only_its_saved_prefix() {
    let directory = Sandbox::new();
    let archive = archive(&directory.0, &FIELDS, 2);
    let speed = reduce_peak(&archive, PeakField::Speed).unwrap();
    assert_eq!(speed.values, [13.0, 0.0, 0.0, 5.0, 17.0, 2.0]);
    assert_eq!(speed.metadata.state, RunState::Interrupted);
    assert_eq!(speed.metadata.quality, ResultQuality::Partial);
    assert_eq!(speed.metadata.frame_count, 2);
    assert_eq!(speed.metadata.expected_frame_count, 3);
    assert_eq!(speed.metadata.sampled_frame_count, 2);
    assert_eq!(speed.metadata.first_elapsed_s, Some(0));
    assert_eq!(speed.metadata.last_elapsed_s, Some(2));
}

#[test]
fn archive_without_frames_reports_no_sample_interval() {
    let directory = Sandbox::new();
    let archive = archive(&directory.0, &FIELDS, 0);
    let depth = reduce_peak(&archive, PeakField::Depth).unwrap();
    assert_eq!(depth.states, [PeakCellState::Missing; 6]);
    assert_eq!(depth.metadata.quality, ResultQuality::Partial);
    assert_eq!(depth.metadata.frame_count, 0);
    assert_eq!(depth.metadata.sampled_frame_count, 0);
    assert_eq!(depth.metadata.first_elapsed_s, None);
    assert_eq!(depth.metadata.last_elapsed_s, None);
}

#[test]
fn corrupted_later_chunk_prevents_returning_a_peak_map() {
    let directory = Sandbox::new();
    let archive = archive(&directory.0, &FIELDS, 3);
    let chunk = archive.path().join("fields/velocity_north/c/2/0/0");
    let mut bytes = fs::read(&chunk).unwrap();
    bytes[0] ^= 1;
    fs::write(chunk, bytes).unwrap();
    let error = reduce_peak(&archive, PeakField::Speed).unwrap_err();
    assert!(matches!(error, Error::Storage(_)), "{error}");
    assert!(
        error
            .to_string()
            .contains("differs from its manifest entry"),
        "{error}"
    );
}
