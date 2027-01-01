use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

use hydroflow_model::{
    manifest::FloatPrecision,
    study::{FieldDimensions, FieldName, Study},
};

use super::{FieldFrame, FieldReader, FieldWriter};
use crate::{EVENTS, FIELDS, SERIES, STUDY, inventory};

struct TestRun(PathBuf);

impl TestRun {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let directory = std::env::temp_dir().join(format!(
            "hydroflow-field-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&directory).unwrap();
        for name in [STUDY, EVENTS, SERIES] {
            fs::write(directory.join(name), []).unwrap();
        }
        Self(directory)
    }

    fn fields(&self) -> PathBuf {
        self.0.join(FIELDS)
    }

    fn open(&self, study: &Study, precision: FloatPrecision, complete: bool) -> FieldReader {
        FieldReader::open(
            &self.fields(),
            study,
            precision,
            complete,
            &inventory::collect(&self.0, false).unwrap(),
            None,
        )
        .unwrap()
    }
}

impl Drop for TestRun {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn study() -> Study {
    serde_json::from_str(include_str!("../../../hydroflow-model/examples/dummy.json")).unwrap()
}

fn signal_writer(path: &Path) -> (Study, FieldWriter) {
    let mut study = study();
    study.outputs.fields.truncate(1);
    study.outputs.fields[0].dimensions = FieldDimensions::Scalar {};
    let writer = FieldWriter::new(path, &study, FloatPrecision::F32).unwrap();
    (study, writer)
}

#[test]
fn complete_grid_round_trips_float64_and_output_times() {
    let run = TestRun::new();
    let study = study();
    let mut writer = FieldWriter::new(&run.fields(), &study, FloatPrecision::F64).unwrap();
    let signal = [-0.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0, 1.1];
    let east = [f64::MIN_POSITIVE; 12];
    let north = [f64::MAX; 12];
    for (time, signal_value) in [(0, signal), (2, east), (4, north)] {
        writer
            .append(
                FieldFrame {
                    elapsed_s: time,
                    values: &[
                        (FieldName::DummyNorthComponent, &north),
                        (FieldName::DummySignal, &signal_value),
                        (FieldName::DummyEastComponent, &east),
                    ],
                },
                None,
            )
            .unwrap();
    }
    writer.finish(true).unwrap();
    let reader = run.open(&study, FloatPrecision::F64, true);
    assert_eq!(reader.frame_count(), 3);
    assert_eq!(reader.elapsed_s(2), Some(4));
    assert_eq!(reader.elapsed_s(3), None);
    for (index, expected) in [signal, east, north].into_iter().enumerate() {
        let actual = reader.read_frame(FieldName::DummySignal, index).unwrap();
        assert!(
            actual
                .iter()
                .map(|value| value.to_bits())
                .eq(expected.map(f64::to_bits))
        );
    }
}

#[test]
fn float32_rejects_rounding_and_can_retry_the_same_frame() {
    let run = TestRun::new();
    let (study, mut writer) = signal_writer(&run.fields());
    for bad in [0.1, f64::MAX, f64::NAN] {
        assert!(
            writer
                .append(
                    FieldFrame {
                        elapsed_s: 0,
                        values: &[(FieldName::DummySignal, &[bad])],
                    },
                    None
                )
                .is_err()
        );
    }
    writer
        .append(
            FieldFrame {
                elapsed_s: 0,
                values: &[(FieldName::DummySignal, &[-0.0])],
            },
            None,
        )
        .unwrap();
    writer.finish(false).unwrap();
    let reader = run.open(&study, FloatPrecision::F32, false);
    let actual = reader.read_frame(FieldName::DummySignal, 0).unwrap();
    assert_eq!(actual[0].to_bits(), (-0.0_f64).to_bits());
    assert!(reader.read_frame(FieldName::DummySignal, 1).is_err());
}

#[test]
fn missing_chunk_is_rejected_even_with_a_recomputed_inventory() {
    let run = TestRun::new();
    let (study, mut writer) = signal_writer(&run.fields());
    writer
        .append(
            FieldFrame {
                elapsed_s: 0,
                values: &[(FieldName::DummySignal, &[0.0])],
            },
            None,
        )
        .unwrap();
    writer.finish(false).unwrap();
    fs::remove_file(run.fields().join("dummy_signal/c/0")).unwrap();
    let failure = FieldReader::open(
        &run.fields(),
        &study,
        FloatPrecision::F32,
        false,
        &inventory::collect(&run.0, false).unwrap(),
        None,
    )
    .unwrap_err();
    assert!(failure.to_string().contains("missing Zarr field entry"));
}

#[test]
fn replacing_a_valid_chunk_after_open_is_rejected_by_its_hash() {
    let run = TestRun::new();
    let (study, mut writer) = signal_writer(&run.fields());
    writer
        .append(
            FieldFrame {
                elapsed_s: 0,
                values: &[(FieldName::DummySignal, &[1.0])],
            },
            None,
        )
        .unwrap();
    writer.finish(false).unwrap();
    let reader = run.open(&study, FloatPrecision::F32, false);
    let chunk = run.fields().join("dummy_signal/c/0");
    super::chunks::write(&chunk, &[2.0], FloatPrecision::F32).unwrap();
    let failure = reader.read_frame(FieldName::DummySignal, 0).unwrap_err();
    assert!(
        failure
            .to_string()
            .contains("differs from its manifest entry")
    );
}
