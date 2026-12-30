use std::{
    fs, io,
    path::{Path, PathBuf},
    process::Command,
    sync::{
        Arc, Barrier,
        atomic::{AtomicU64, Ordering},
    },
};

use hydroflow_model::{
    contract::{Finite, Index, SafeUint, Timestamp},
    manifest::{FloatPrecision, RelativePath, RunId, RunManifest, RunState, Sha256},
    study::{FieldName, Study},
};
use hydroflow_store::{ArchiveWriter, FieldFrame, RunArchive, SeriesSample, resolved_study_sha256};
use serde_json::{Value, json};
use sha2::{Digest, Sha256 as Hasher};

#[path = "archive/restart.rs"]
mod restart;

const STUDY: &[u8] = include_bytes!("../../hydroflow-model/examples/dummy.json");
const MANIFEST: &[u8] = include_bytes!("../../hydroflow-model/examples/manifest.json");
const INTERRUPTED_DIR: &str = "HYDROFLOW_TEST_INTERRUPTED_ARCHIVE_DIR";
static NEXT_DIRECTORY: AtomicU64 = AtomicU64::new(0);

struct Sandbox(PathBuf);

impl Sandbox {
    fn new() -> Self {
        loop {
            let id = NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed);
            let path =
                std::env::temp_dir().join(format!("hydroflow-store-{}-{id}", std::process::id()));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("create test directory: {error}"),
            }
        }
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn study() -> Study {
    serde_json::from_slice(STUDY).unwrap()
}

fn manifest(id: &str) -> RunManifest {
    let mut manifest: RunManifest = serde_json::from_slice(MANIFEST).unwrap();
    manifest.run_id = RunId::new(id).unwrap();
    manifest
}

fn writer(parent: &Path, id: &str, study: &Study) -> ArchiveWriter {
    ArchiveWriter::new(parent, RunId::new(id).unwrap(), study, FloatPrecision::F64).unwrap()
}

fn append_frame(writer: &mut ArchiveWriter, elapsed_s: u32) {
    let values: Vec<_> = (0..12).map(|cell| f64::from(cell + elapsed_s)).collect();
    writer
        .append_frame(FieldFrame {
            elapsed_s,
            values: &[
                (FieldName::DummySignal, &values),
                (FieldName::DummyEastComponent, &[1.0; 12]),
                (FieldName::DummyNorthComponent, &[-0.0; 12]),
            ],
        })
        .unwrap();
}

fn complete_writer(parent: &Path, id: &str, study: &Study) -> ArchiveWriter {
    let mut writer = writer(parent, id, study);
    for elapsed_s in [0, 2, 4] {
        append_frame(&mut writer, elapsed_s);
    }
    writer
}

#[test]
fn archive_can_be_moved_and_read_without_original_inputs() {
    let sandbox = Sandbox::new();
    let study = study();
    let mut writer = complete_writer(sandbox.path(), "original", &study);
    let source = sandbox.path().join("source.bin");
    let input = RelativePath::new("inputs/grid/source.bin").unwrap();
    fs::write(&source, [1, 2, 255]).unwrap();
    writer
        .add_input(&input, fs::File::open(&source).unwrap())
        .unwrap();
    let sample = SeriesSample {
        elapsed_s: 2,
        name: "diagnostic".to_owned(),
        value: Finite::new(f64::from_bits(0x3ff0_0000_0000_0001)).unwrap(),
    };
    let event = json!({"type": "progress", "time": 2});
    writer.append_event(&event).unwrap();
    writer.append_series(&sample).unwrap();
    assert_eq!(
        writer.study_sha256(),
        &resolved_study_sha256(&study).unwrap()
    );

    let archive = writer.finish(manifest("original")).unwrap();
    let relocated = sandbox.path().join("renamed archive");
    assert_eq!(archive.fields().unwrap().frame_count(), 3);
    assert_eq!(
        archive
            .fields()
            .unwrap()
            .read_frame(FieldName::DummySignal, 2)
            .unwrap()[11],
        15.0
    );
    fs::rename(archive.path(), &relocated).unwrap();
    fs::remove_file(source).unwrap();

    let reopened = RunArchive::open(&relocated).unwrap();
    assert_eq!(reopened.study(), &study);
    assert_eq!(reopened.manifest(), archive.manifest());
    assert_eq!(reopened.read_input(&input).unwrap(), [1, 2, 255]);
    assert_eq!(reopened.read_events::<Value>().unwrap(), [event]);
    assert_eq!(reopened.read_series().unwrap(), [sample]);
    let fields = reopened.fields().unwrap();
    assert_eq!(fields.elapsed_s(2), Some(4));
    assert_eq!(
        fields
            .read_frame(FieldName::DummyNorthComponent, 2)
            .unwrap()[0]
            .to_bits(),
        (-0.0_f64).to_bits()
    );

    let bytes = fs::read(relocated.join("study.resolved.json")).unwrap();
    let expected_hash = Sha256::new(&format!("{:x}", Hasher::digest(bytes))).unwrap();
    assert_eq!(reopened.manifest().resolved_study_sha256, expected_hash);
}

#[test]
fn studies_without_terrain_metadata_keep_their_v1_digests() {
    let hydraulic = serde_json::from_slice(include_bytes!(
        "../../hydroflow-model/examples/hydraulic.json"
    ))
    .unwrap();
    for (study, expected) in [
        (
            study(),
            "5ded76cf6edc3200cc74d7deb3d9019d968c663e4f01d02b8c80ffe30dad9063",
        ),
        (
            hydraulic,
            "8ec8e7690e51b76564f901a3f5b1ff8f49cabe53de3bb31393afeeefb40d2703",
        ),
    ] {
        assert_eq!(resolved_study_sha256(&study).unwrap().as_str(), expected);
    }
}

#[test]
fn equivalent_runs_have_identical_inventories() {
    let sandbox = Sandbox::new();
    let first = complete_writer(sandbox.path(), "first", &study())
        .finish(manifest("first"))
        .unwrap();
    let mut second_manifest = manifest("second");
    second_manifest.timestamps.finished_at = Some(Timestamp::new("2026-01-02T00:00:00Z").unwrap());
    let second = complete_writer(sandbox.path(), "second", first.study())
        .finish(second_manifest)
        .unwrap();
    assert!(first.manifest().matches_replay(second.manifest()));
}

#[test]
fn changed_and_missing_bytes_prevent_open_and_readback() {
    let sandbox = Sandbox::new();
    let mut writer = complete_writer(sandbox.path(), "altered", &study());
    writer.append_event(&json!({"step": 2})).unwrap();
    let archive = writer.finish(manifest("altered")).unwrap();
    let chunk = archive.path().join("fields/dummy_signal/c/0/0/0");
    let original = fs::read(&chunk).unwrap();
    let mut modified = original.clone();
    modified[12] ^= 0x01;
    fs::write(&chunk, modified).unwrap();
    let error = RunArchive::open(archive.path()).unwrap_err().to_string();
    assert!(
        error.contains("integrity check failed for fields/dummy_signal/c/0/0/0"),
        "{error}"
    );
    assert!(
        archive
            .fields()
            .unwrap()
            .read_frame(FieldName::DummySignal, 0)
            .is_err()
    );
    fs::remove_file(&chunk).unwrap();
    let error = RunArchive::open(archive.path()).unwrap_err().to_string();
    assert!(
        error.contains("missing archive artefact fields/dummy_signal/c/0/0/0"),
        "{error}"
    );
    fs::write(chunk, original).unwrap();

    fs::write(archive.path().join("events.jsonl"), b"{\"step\":3}\n").unwrap();
    assert!(archive.read_events::<Value>().is_err());
    assert!(RunArchive::open(archive.path()).is_err());
}

#[test]
fn study_identity_includes_whitespace_and_incomplete_records_are_rejected() {
    let sandbox = Sandbox::new();
    let mut writer = complete_writer(sandbox.path(), "exact-bytes", &study());
    writer.append_event(&json!({"step": 2})).unwrap();
    let archive = writer.finish(manifest("exact-bytes")).unwrap();

    let study_path = archive.path().join("study.resolved.json");
    let original = fs::read(&study_path).unwrap();
    let mut changed = original.clone();
    *changed.last_mut().unwrap() = b' ';
    let resolved: Study = serde_json::from_slice(&changed).unwrap();
    assert_eq!(archive.study(), &resolved);
    fs::write(&study_path, changed).unwrap();
    let error = RunArchive::open(archive.path()).unwrap_err().to_string();
    assert!(
        error.contains("integrity check failed for study.resolved.json"),
        "{error}"
    );
    fs::write(study_path, original).unwrap();

    let mut manifest = archive.manifest().clone();
    let events_path = archive.path().join("events.jsonl");
    let mut bytes = fs::read(&events_path).unwrap();
    assert_eq!(bytes.pop(), Some(b'\n'));
    fs::write(events_path, &bytes).unwrap();
    let event = manifest
        .artefacts
        .iter_mut()
        .find(|artefact| artefact.path.as_str() == "events.jsonl")
        .unwrap();
    event.sha256 = Sha256::new(&format!("{:x}", Hasher::digest(&bytes))).unwrap();
    event.size_bytes = SafeUint::new(bytes.len() as u64).unwrap();
    fs::write(
        archive.path().join("manifest.json"),
        serde_json::to_vec(&manifest).unwrap(),
    )
    .unwrap();
    let error = RunArchive::open(archive.path()).unwrap_err().to_string();
    assert!(error.contains("incomplete archive record line"), "{error}");
}

#[test]
fn terminal_aborted_runs_preserve_valid_prefixes() {
    let sandbox = Sandbox::new();
    let mut writer = writer(sandbox.path(), "interrupted", &study());
    append_frame(&mut writer, 0);
    let mut interrupted = manifest("interrupted");
    interrupted.state = RunState::Interrupted;
    interrupted.exit_code = None;
    let archive = writer.finish(interrupted).unwrap();
    let reopened = RunArchive::open(archive.path()).unwrap();
    assert_eq!(reopened.manifest().state, RunState::Interrupted);
    assert_eq!(reopened.fields().unwrap().frame_count(), 1);

    let mut cancelled = manifest("cancelled");
    cancelled.state = RunState::Cancelled;
    cancelled.timestamps.started_at = None;
    cancelled.exit_code = None;
    cancelled.resources.cpu_threads = Index::new(0).unwrap();
    let archive = self::writer(sandbox.path(), "cancelled", &study())
        .finish(cancelled)
        .unwrap();
    assert!(RunArchive::open(archive.path()).unwrap().fields().is_none());
}

#[test]
fn completed_runs_require_every_frame_and_existing_destinations_are_preserved() {
    let sandbox = Sandbox::new();
    let mut writer = writer(sandbox.path(), "missing-frames", &study());
    append_frame(&mut writer, 0);
    assert!(writer.finish(manifest("missing-frames")).is_err());
    assert_eq!(fs::read_dir(sandbox.path()).unwrap().count(), 0);

    let writer = complete_writer(sandbox.path(), "pre-existing", &study());
    let destination = sandbox.path().join("pre-existing");
    fs::create_dir(&destination).unwrap();
    assert!(writer.finish(manifest("pre-existing")).is_err());
    assert_eq!(fs::read_dir(destination).unwrap().count(), 0);
}

#[test]
fn only_one_concurrent_writer_can_publish_the_same_run() {
    let sandbox = Sandbox::new();
    let barrier = Arc::new(Barrier::new(2));
    let results = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..2)
            .map(|worker| {
                let barrier = barrier.clone();
                let parent = sandbox.path();
                scope.spawn(move || {
                    let mut writer = complete_writer(parent, "parallel", &study());
                    writer.append_event(&json!({"worker": worker})).unwrap();
                    barrier.wait();
                    writer.finish(manifest("parallel"))
                })
            })
            .collect();
        workers
            .into_iter()
            .map(|worker| worker.join().unwrap())
            .collect::<Vec<_>>()
    });
    let winners: Vec<_> = results
        .iter()
        .filter_map(|result| result.as_ref().ok())
        .collect();
    assert_eq!(winners.len(), 1);
    let reopened = RunArchive::open(winners[0].path()).unwrap();
    assert_eq!(
        reopened.read_events::<Value>().unwrap(),
        winners[0].read_events::<Value>().unwrap()
    );
    assert_eq!(fs::read_dir(sandbox.path()).unwrap().count(), 1);
}

#[test]
fn interruption_leaves_no_apparently_valid_directory() {
    let sandbox = Sandbox::new();
    let child = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "interrupted_writer_child"])
        .env(INTERRUPTED_DIR, sandbox.path())
        .output()
        .unwrap();
    assert_eq!(
        child.status.code(),
        Some(23),
        "{}",
        String::from_utf8_lossy(&child.stderr)
    );
    assert!(!sandbox.path().join("interrupted-write").exists());
    let leftovers: Vec<_> = fs::read_dir(sandbox.path())
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    assert_eq!(leftovers.len(), 1);
    assert!(RunArchive::open(&leftovers[0]).is_err());

    let archive = complete_writer(sandbox.path(), "interrupted-write", &study())
        .finish(manifest("interrupted-write"))
        .unwrap();
    assert!(RunArchive::open(archive.path()).is_ok());

    let staging = sandbox.path().join(".hydroflow-staging-with-manifest");
    fs::rename(archive.path(), &staging).unwrap();
    assert!(RunArchive::open(&staging).is_err());
    assert!(RunArchive::open(&staging.join("fields/..")).is_err());
}

#[test]
fn interrupted_writer_child() {
    let Some(parent) = std::env::var_os(INTERRUPTED_DIR) else {
        return;
    };
    let mut writer = complete_writer(Path::new(&parent), "interrupted-write", &study());
    writer.append_event(&json!({"type": "last_event"})).unwrap();
    std::process::exit(23);
}

#[cfg(unix)]
#[test]
fn symlinks_are_rejected_even_when_target_bytes_match() {
    use std::os::unix::fs::symlink;

    let sandbox = Sandbox::new();
    let archive = complete_writer(sandbox.path(), "linked", &study())
        .finish(manifest("linked"))
        .unwrap();
    let link = sandbox.path().join("archive-link");
    symlink(archive.path(), &link).unwrap();
    assert!(RunArchive::open(&link).is_err());
    assert!(RunArchive::open(&link.join(".")).is_err());

    let manifest = archive.path().join("manifest.json");
    let external = sandbox.path().join("external-manifest");
    fs::rename(&manifest, &external).unwrap();
    symlink(&external, &manifest).unwrap();
    assert!(RunArchive::open(archive.path()).is_err());
    fs::remove_file(&manifest).unwrap();
    fs::rename(external, manifest).unwrap();

    let field_root = archive.path().join("fields");
    let external = sandbox.path().join("external-fields");
    fs::rename(&field_root, &external).unwrap();
    symlink(external, field_root).unwrap();
    let reader = archive.fields().unwrap();
    assert!(reader.read_frame(FieldName::DummySignal, 0).is_err());
    assert!(RunArchive::open(archive.path()).is_err());
}

#[test]
fn legacy_study_retains_its_resolved_digest() {
    // Measured with the v1 serializer before adding the optional geometry fields.
    let expected = "5ded76cf6edc3200cc74d7deb3d9019d968c663e4f01d02b8c80ffe30dad9063";
    assert_eq!(resolved_study_sha256(&study()).unwrap().as_str(), expected);
}

#[test]
fn archived_geometry_is_retained_and_replays_deterministically() {
    let sandbox = Sandbox::new();
    let mut document: Value = serde_json::from_slice(STUDY).unwrap();
    document["domain"]["probes"] = json!([
        {"id": "bridge", "point": {"easting_m": 700002.75, "northing_m": 6599998.25}}
    ]);
    document["domain"]["sections"] = json!([
        {
            "id": "reach",
            "start": {"easting_m": 700000.25, "northing_m": 6600000.75},
            "end": {"easting_m": 700010.25, "northing_m": 6599993.25}
        }
    ]);
    let with_geometry: Study = serde_json::from_value(document).unwrap();
    assert_ne!(
        resolved_study_sha256(&with_geometry).unwrap(),
        resolved_study_sha256(&study()).unwrap()
    );

    let first = complete_writer(sandbox.path(), "geometry", &with_geometry)
        .finish(manifest("geometry"))
        .unwrap();
    let archived = RunArchive::open(first.path()).unwrap();
    assert_eq!(archived.study(), &with_geometry);
    let second = complete_writer(sandbox.path(), "geometry-replay", archived.study())
        .finish(manifest("geometry-replay"))
        .unwrap();
    assert!(archived.manifest().matches_replay(second.manifest()));
}
