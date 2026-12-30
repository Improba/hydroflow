use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};

use hydroflow_model::{
    contract::Index,
    manifest::{ExitCode, FloatPrecision, RunManifest},
};
use hydroflow_store::{ArchiveWriter, FieldFrame};
use serde_json::{Value, json};

use super::*;
use crate::export;

const HYDRAULIC: &[u8] = include_bytes!("../../../../hydroflow-model/examples/hydraulic.json");
const MANIFEST: &[u8] = include_bytes!("../../../../hydroflow-model/examples/manifest.json");
static NEXT: AtomicU64 = AtomicU64::new(0);

struct TestRoot(PathBuf);

impl TestRoot {
    fn new() -> Self {
        loop {
            let seq = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir()
                .join(format!("hydroflow-readings-{}-{seq}", std::process::id()));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("create readings test root: {error}"),
            }
        }
    }
}

impl Drop for TestRoot {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn point(easting_m: f64, northing_m: f64) -> StudyPoint {
    StudyPoint {
        easting_m: Finite::new(easting_m).unwrap(),
        northing_m: Finite::new(northing_m).unwrap(),
    }
}

fn study() -> Study {
    let mut study: Value = serde_json::from_slice(HYDRAULIC).unwrap();
    let start = point(700000.25, 6600000.75);
    let end = point(700010.25, 6599994.75);
    study["domain"]["probes"] = json!([{"id":"bridge", "point":point(700005.25, 6599997.75)}]);
    study["domain"]["sections"] = json!([{"id":"diagonal", "start":start, "end":end}]);
    serde_json::from_value(study).unwrap()
}

fn archive(root: &TestRoot, study: &Study, state: RunState, depths: &[[f64; 6]]) -> RunArchive {
    let mut manifest: RunManifest = serde_json::from_slice(MANIFEST).unwrap();
    manifest.model = Model::Swe2d;
    manifest.state = state;
    manifest.warnings.clear();
    manifest.exit_code = match state {
        RunState::Completed => Some(ExitCode(0)),
        RunState::Failed if !depths.is_empty() => Some(ExitCode(1)),
        _ => None,
    };
    if depths.is_empty() {
        manifest.timestamps.started_at = None;
        manifest.resources.cpu_threads = Index::new(0).unwrap();
    }
    let mut writer =
        ArchiveWriter::new(&root.0, manifest.run_id.clone(), study, FloatPrecision::F64).unwrap();
    for (index, depth) in depths.iter().enumerate() {
        let east = depth.map(|depth| if depth > 0.000001 { 3. } else { 0. });
        let north = depth.map(|depth| if depth > 0.000001 { 4. } else { 0. });
        let values: &[(FieldName, &[f64])] = &[
            (FieldName::Depth, depth),
            (FieldName::VelocityEast, &east),
            (FieldName::VelocityNorth, &north),
        ];
        let selected = values
            .iter()
            .copied()
            .filter(|(name, _)| study.outputs.fields.iter().any(|field| field.name == *name))
            .collect::<Vec<_>>();
        let elapsed_s = (index as u32) * 2;
        writer
            .append_frame(FieldFrame {
                elapsed_s,
                values: &selected,
            })
            .unwrap();
        writer
            .append_event(&json!({"elapsed_s":elapsed_s}))
            .unwrap();
    }
    writer.finish(manifest).unwrap()
}

fn csv(archive: &RunArchive) -> String {
    let mut output = Vec::new();
    export::series::write(archive, &mut output).unwrap();
    String::from_utf8(output).unwrap()
}

#[test]
fn point_reads_the_registered_cell_and_keeps_earliest_peaks_on_a_partial_run() {
    let root = TestRoot::new();
    let thin = 0.0000005;
    let archive = archive(
        &root,
        &study(),
        RunState::Interrupted,
        &[[1., 2., 3., 4., thin, 6.], [1., 2., 3., 4., thin, 6.]],
    );
    let input = SeriesInput::Probe {
        id: Label::new("bridge").unwrap(),
    };
    let result = sample_series(&archive, &input).unwrap();
    let value = serde_json::to_value(&result).unwrap();
    assert_eq!(
        serde_json::from_value::<SampledSeries>(value.clone()).unwrap(),
        result
    );
    assert_eq!(value["source"]["quality"], "partial");
    assert_eq!(value["source"]["stored_frames"], 2);
    assert_eq!(value["source"]["scheduled_frames"], 3);
    assert_eq!(value["source"]["period_s"], 2);
    assert_eq!(
        value["source"]["interval"],
        json!({"first_elapsed_s":0,"last_elapsed_s":2})
    );
    assert_eq!(value["data"]["cell"], json!({"row":1,"column":1}));
    assert_eq!(
        value["data"]["applicability"],
        json!({"status":"unverified","reason":"missing_mask"})
    );
    assert_eq!(
        value["data"]["samples"][1],
        json!({
            "frame_index":1, "elapsed_s":2, "depth_m":thin, "velocity_east_m_s":0.0,
            "velocity_north_m_s":0.0, "speed_m_s":0.0, "wetness":"thin_film"
        })
    );
    assert_eq!(
        value["data"]["peaks"]["depth"],
        json!({"frame_index":0,"elapsed_s":0,"value":thin})
    );
    assert_eq!(
        value["data"]["peaks"]["speed"],
        json!({"frame_index":0,"elapsed_s":0,"value":0.0})
    );
    assert!(csv(&archive).contains(",2,probe,\"bridge\",depth,m,0.0000005,containing_cell,"));
}

#[test]
fn section_flux_matches_csv_and_profile_walk_handles_corners_in_both_directions() {
    let root = TestRoot::new();
    let archive = archive(
        &root,
        &study(),
        RunState::Completed,
        &[
            [2., 0., 0., 0., 0., 0.],
            [1., 0., 0., 0., 3., 0.],
            [2., 0., 0., 0., 4., 0.],
        ],
    );
    let id = Label::new("diagonal").unwrap();
    let input = SeriesInput::Section { id: id.clone() };
    let series = sample_series(&archive, &input).unwrap();
    let SeriesData::Section {
        start,
        end,
        samples,
        peak,
        ..
    } = series.data
    else {
        panic!("expected section data");
    };
    // Each span advances 5 m east and 3 m south. The left-normal velocity
    // integrated over one span is 3*3 + 4*5 = 29 m²/s.
    let csv = csv(&archive);
    for (sample, expected) in samples.iter().zip([58., 116., 174.]) {
        let row = csv
            .lines()
            .find(|line| {
                line.contains(&format!(
                    ",{},section,\"diagonal\",discharge,",
                    sample.elapsed_s
                ))
            })
            .unwrap();
        let exported = row.split(',').nth(16).unwrap().parse::<f64>().unwrap();
        let sampled = sample.discharge_m3_s.unwrap().get();
        assert_eq!(sampled, exported);
        assert!((sampled - expected).abs() < 1e-12);
    }
    assert_eq!(peak.unwrap().elapsed_s, 4);
    let reverse = sample_series(
        &archive,
        &SeriesInput::Segment {
            start: end,
            end: start,
        },
    )
    .unwrap();
    let SeriesData::Section { peak, .. } = reverse.data else {
        panic!("expected section data")
    };
    assert_eq!(peak.unwrap().elapsed_s, 0);
    assert!((peak.unwrap().value.get() + 58.).abs() < 1e-12);

    let profile = sample_profile(&archive, &ProfileInput::Section { id, frame_index: 0 }).unwrap();
    assert_eq!(profile.elapsed_s, Some(0));
    assert_eq!(profile.spans.len(), 2);
    let [first, second] = profile.spans.as_slice() else {
        panic!("expected two spans")
    };
    assert_eq!(first.cell, SampleCell { row: 0, column: 0 });
    assert_eq!(second.cell, SampleCell { row: 1, column: 1 });
    assert_eq!(first.end_distance_m, 34_f64.sqrt());
    assert_eq!(second.start_distance_m, first.end_distance_m);
    assert_eq!(second.end_distance_m, profile.length_m.get());
    assert_eq!(first.surface_m, Some(Finite::new(2.).unwrap()));
    assert_eq!(first.values.speed_m_s, Some(Finite::new(5.).unwrap()));
    assert_eq!(second.values.wetness, Wetness::Dry);
    assert_eq!(second.surface_m, None);
    let reversed = sample_profile(
        &archive,
        &ProfileInput::Segment {
            start: end,
            end: start,
            frame_index: 0,
        },
    )
    .unwrap();
    assert_eq!(reversed.spans[0].cell, second.cell);
    assert_eq!(reversed.spans[1].cell, first.cell);
    let value = serde_json::to_value(&profile).unwrap();
    assert_eq!(value["spans"][0]["depth_m"], 2.0);
    assert_eq!(
        serde_json::from_value::<SampledProfile>(value).unwrap(),
        profile
    );
}

#[test]
fn missing_fields_empty_archives_and_invalid_profiles_remain_explicit() {
    let root = TestRoot::new();
    let mut study = study();
    study
        .outputs
        .fields
        .retain(|field| field.name == FieldName::VelocityEast);
    let interrupted = archive(&root, &study, RunState::Interrupted, &[[1.; 6]]);
    let start = point(700000.25, 6600000.75);
    let end = point(700010.25, 6599994.75);
    let input = ProfileInput::Segment {
        start,
        end,
        frame_index: 1,
    };
    assert!(sample_profile(&interrupted, &input).is_err());
    let profile = sample_profile(
        &interrupted,
        &ProfileInput::Segment {
            start,
            end,
            frame_index: 0,
        },
    )
    .unwrap();
    assert_eq!(profile.spans[0].values.wetness, Wetness::Missing);
    assert_eq!(
        profile.spans[0].values.velocity_east_m_s,
        Some(Finite::new(3.).unwrap())
    );
    assert_eq!(profile.spans[0].values.speed_m_s, None);
    assert_eq!(profile.spans[0].surface_m, None);
    let section = sample_series(&interrupted, &SeriesInput::Segment { start, end }).unwrap();
    let SeriesData::Section { samples, peak, .. } = section.data else {
        panic!("expected section data")
    };
    assert_eq!(samples[0].discharge_m3_s, None);
    assert_eq!(peak, None);

    let empty_root = TestRoot::new();
    let empty = archive(&empty_root, &study, RunState::Failed, &[]);
    let profile = sample_profile(&empty, &input).unwrap();
    assert_eq!(profile.source.interval, None);
    assert_eq!(profile.elapsed_s, None);
    assert_eq!(profile.spans.len(), 2);
    assert_eq!(profile.spans[1].bed_m.get(), 0.1);
    assert_eq!(profile.spans[1].values.velocity_east_m_s, None);
    assert!(
        sample_profile(
            &empty,
            &ProfileInput::Segment {
                start,
                end: start,
                frame_index: 0
            }
        )
        .is_err()
    );
    let outside = point(0., 0.);
    assert!(
        sample_series(
            &empty,
            &SeriesInput::Segment {
                start,
                end: outside
            }
        )
        .is_err()
    );
    let point = sample_series(&interrupted, &SeriesInput::Point { point: outside }).unwrap();
    let SeriesData::Point { cell, samples, .. } = point.data else {
        panic!("expected point data")
    };
    assert!(cell.is_none());
    assert_eq!(samples[0].values.wetness, Wetness::Missing);
}
