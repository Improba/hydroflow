use super::*;
use hydroflow_model::manifest::ArtefactKind;

const CHECKPOINT: &str = "checkpoints/latest.bin";
const MAXIMA: &str = "diagnostics/maxima.json";

fn interrupted(id: &str) -> RunManifest {
    let mut manifest = manifest(id);
    manifest.state = RunState::Interrupted;
    manifest.exit_code = None;
    manifest
}

#[test]
fn publishes_latest_checkpoint_and_maxima_as_other_artefacts() {
    let sandbox = Sandbox::new();
    let mut writer = writer(sandbox.path(), "resumable", &study());
    writer.write_checkpoint(b"first").unwrap();
    writer.write_checkpoint(b"last").unwrap();
    let maxima = br#"{"depth_m":[2.0]}"#;
    writer.write_maxima(maxima).unwrap();
    assert!(!sandbox.path().join("resumable").exists());
    let archive = writer.finish(interrupted("resumable")).unwrap();
    let reopened = RunArchive::open(archive.path()).unwrap();

    for (name, bytes) in [(CHECKPOINT, &b"last"[..]), (MAXIMA, &maxima[..])] {
        let entry = reopened
            .manifest()
            .artefacts
            .iter()
            .find(|artefact| artefact.path.as_str() == name)
            .unwrap();
        assert_eq!(entry.kind, ArtefactKind::Other);
        assert_eq!(entry.size_bytes.get(), bytes.len() as u64);
        assert_eq!(
            entry.sha256.as_str(),
            format!("{:x}", Hasher::digest(bytes))
        );
    }
    assert_eq!(reopened.manifest().resources.field_bytes.get(), 0);
    assert_eq!(reopened.read_checkpoint().unwrap(), b"last");
    assert_eq!(reopened.read_maxima().unwrap(), maxima);

    fs::write(archive.path().join(CHECKPOINT), b"same").unwrap();
    assert!(reopened.read_checkpoint().is_err());
    assert!(RunArchive::open(archive.path()).is_err());
    fs::write(archive.path().join(CHECKPOINT), b"last").unwrap();
    fs::write(archive.path().join(MAXIMA), b"{}").unwrap();
    assert!(reopened.read_maxima().is_err());
    assert!(RunArchive::open(archive.path()).is_err());
}

#[test]
fn discards_checkpoint_when_a_run_completes_or_is_cancelled() {
    let sandbox = Sandbox::new();
    let study = study();
    let mut completed = complete_writer(sandbox.path(), "completed", &study);
    completed.write_checkpoint(b"older-state").unwrap();
    let completed = completed.finish(manifest("completed")).unwrap();

    let mut cancelled = writer(sandbox.path(), "cancelled", &study);
    cancelled.write_checkpoint(b"older-state").unwrap();
    let mut status = manifest("cancelled");
    status.state = RunState::Cancelled;
    status.exit_code = None;
    let cancelled = cancelled.finish(status).unwrap();
    for archive in [completed, cancelled] {
        assert!(!archive.path().join("checkpoints").exists());
        assert!(
            RunArchive::open(archive.path())
                .unwrap()
                .read_checkpoint()
                .is_err()
        );
    }
}

#[test]
fn rejects_unknown_or_oversize_payloads_before_opening() {
    let sandbox = Sandbox::new();
    let mut writer = writer(sandbox.path(), "invalid-payload", &study());
    writer.write_checkpoint(b"last").unwrap();
    writer.write_maxima(b"{}").unwrap();
    let archive = writer.finish(interrupted("invalid-payload")).unwrap();

    for name in ["checkpoints/old.bin", "diagnostics/extra.json"] {
        fs::write(archive.path().join(name), b"extra").unwrap();
        let error = RunArchive::open(archive.path()).unwrap_err().to_string();
        assert!(error.contains("unexpected archive entry"), "{error}");
        fs::remove_file(archive.path().join(name)).unwrap();
    }
    // Room for the largest grid, divided or not: 464 and 100 bytes per cell.
    for (name, limit) in [(CHECKPOINT, 1_881_065_536), (MAXIMA, 400_001_024)] {
        let file = fs::File::options()
            .write(true)
            .open(archive.path().join(name))
            .unwrap();
        file.set_len(limit + 1).unwrap();
        let error = RunArchive::open(archive.path()).unwrap_err().to_string();
        assert!(error.contains("exceeds"), "{error}");
        file.set_len(if name == CHECKPOINT { 4 } else { 2 })
            .unwrap();
    }
    assert!(RunArchive::open(archive.path()).is_ok());
}

#[cfg(unix)]
#[test]
fn rejects_linked_checkpoint_files_and_directories_at_read_time() {
    use std::os::unix::fs::symlink;

    let sandbox = Sandbox::new();
    let mut writer = writer(sandbox.path(), "linked-checkpoint", &study());
    writer.write_checkpoint(b"last").unwrap();
    let archive = writer.finish(interrupted("linked-checkpoint")).unwrap();

    for name in [CHECKPOINT, "checkpoints"] {
        let path = archive.path().join(name);
        let outside = sandbox.path().join("outside");
        fs::rename(&path, &outside).unwrap();
        symlink(&outside, &path).unwrap();
        assert!(archive.read_checkpoint().is_err());
        assert!(RunArchive::open(archive.path()).is_err());
        fs::remove_file(&path).unwrap();
        fs::rename(outside, path).unwrap();
    }
}

#[test]
fn prefix_copy_preserves_frames_and_csv_without_other_payloads() {
    let sandbox = Sandbox::new();
    let study = study();
    let mut prefix = writer(sandbox.path(), "prefix", &study);
    for time in [0, 2] {
        append_frame(&mut prefix, time);
        prefix.append_series(&sample(time)).unwrap();
    }
    prefix.append_event(&json!({"origin": "parent"})).unwrap();
    prefix.write_checkpoint(b"from-parent").unwrap();
    prefix.write_maxima(b"{}").unwrap();
    let prefix = prefix.finish(interrupted("prefix")).unwrap();

    let mut child = writer(sandbox.path(), "child", &study);
    let event = json!({"origin": "child"});
    child.append_event(&event).unwrap();
    child.copy_prefix(&prefix).unwrap();
    append_frame(&mut child, 4);
    child.append_series(&sample(4)).unwrap();
    let child = child.finish(manifest("child")).unwrap();

    let mut full = complete_writer(sandbox.path(), "direct", &study);
    for time in [0, 2, 4] {
        full.append_series(&sample(time)).unwrap();
    }
    let full = full.finish(manifest("direct")).unwrap();
    let payloads = |archive: &RunArchive| {
        archive
            .manifest()
            .artefacts
            .iter()
            .filter(|entry| {
                entry.kind == ArtefactKind::Field || entry.path.as_str() == "series.csv"
            })
            .cloned()
            .collect::<Vec<_>>()
    };
    assert_eq!(payloads(&child), payloads(&full));
    assert_eq!(child.read_events::<Value>().unwrap(), [event]);
    assert!(child.read_maxima().is_err());
    assert!(child.read_checkpoint().is_err());
}

#[test]
fn prefix_copy_requires_matching_study_precision_and_empty_output() {
    let sandbox = Sandbox::new();
    let study = study();
    let prefix = complete_writer(sandbox.path(), "prefix-check", &study)
        .finish(manifest("prefix-check"))
        .unwrap();
    let mut other_study = study.clone();
    other_study.conditions.start_time_utc = Timestamp::new("2026-01-02T03:04:05Z").unwrap();
    let mut other = writer(sandbox.path(), "other-study", &other_study);
    assert!(other.copy_prefix(&prefix).is_err());

    let mut lower_precision = ArchiveWriter::new(
        sandbox.path(),
        RunId::new("lower-precision").unwrap(),
        &study,
        FloatPrecision::F32,
    )
    .unwrap();
    assert!(lower_precision.copy_prefix(&prefix).is_err());

    let mut populated_fields = writer(sandbox.path(), "populated-fields", &study);
    append_frame(&mut populated_fields, 0);
    assert!(populated_fields.copy_prefix(&prefix).is_err());

    let mut populated_series = writer(sandbox.path(), "populated-series", &study);
    populated_series.append_series(&sample(0)).unwrap();
    assert!(populated_series.copy_prefix(&prefix).is_err());
}

#[test]
fn prefix_copy_detects_changed_source_frames_and_series() {
    let sandbox = Sandbox::new();
    let study = study();
    let prefix = complete_writer(sandbox.path(), "altered-prefix", &study)
        .finish(manifest("altered-prefix"))
        .unwrap();
    let series = prefix.path().join("series.csv");
    let original = fs::read(&series).unwrap();
    fs::write(&series, b"elapsed_s,name,value\n0,diagnostic,9\n").unwrap();
    let mut child = writer(sandbox.path(), "child-retry", &study);
    assert!(child.copy_prefix(&prefix).is_err());
    fs::write(&series, original).unwrap();

    let bad_chunk = prefix.path().join("fields/dummy_signal/c/2/0/0");
    let mut bytes = fs::read(&bad_chunk).unwrap();
    bytes[10] ^= 1;
    fs::write(&bad_chunk, bytes).unwrap();
    assert!(child.copy_prefix(&prefix).is_err());
    assert!(child.finish(interrupted("child-retry")).is_err());
    assert!(!sandbox.path().join("child-retry").exists());
}

#[test]
fn prefix_copy_preserves_alternate_valid_wire_encodings() {
    let sandbox = Sandbox::new();
    let study = study();
    let mut prefix = writer(sandbox.path(), "other-encoding", &study);
    append_frame(&mut prefix, 0);
    prefix.append_series(&sample(0)).unwrap();
    let prefix = prefix.finish(interrupted("other-encoding")).unwrap();

    let chunk = "fields/dummy_signal/c/0/0/0";
    let mut gzip = fs::read(prefix.path().join(chunk)).unwrap();
    gzip[4..8].copy_from_slice(&1234_u32.to_le_bytes()); // gzip modification time
    let series = b"elapsed_s,name,value\n000,diagnostic,1.0000000000000002\n";
    let mut inventory = prefix.manifest().clone();
    for (name, bytes) in [(chunk, gzip.as_slice()), ("series.csv", series.as_slice())] {
        fs::write(prefix.path().join(name), bytes).unwrap();
        let entry = inventory
            .artefacts
            .iter_mut()
            .find(|entry| entry.path.as_str() == name)
            .unwrap();
        entry.sha256 = Sha256::new(&format!("{:x}", Hasher::digest(bytes))).unwrap();
        entry.size_bytes = SafeUint::new(bytes.len() as u64).unwrap();
    }
    fs::write(
        prefix.path().join("manifest.json"),
        serde_json::to_vec(&inventory).unwrap(),
    )
    .unwrap();

    let prefix = RunArchive::open(prefix.path()).unwrap();
    assert_eq!(prefix.read_series().unwrap(), [sample(0)]);
    let mut child = writer(sandbox.path(), "same-encoding", &study);
    child.copy_prefix(&prefix).unwrap();
    let child = child.finish(interrupted("same-encoding")).unwrap();
    assert_eq!(fs::read(child.path().join(chunk)).unwrap(), gzip);
    assert_eq!(fs::read(child.path().join("series.csv")).unwrap(), series);
}

fn sample(elapsed_s: u32) -> SeriesSample {
    SeriesSample {
        elapsed_s,
        name: "diagnostic".to_owned(),
        value: Finite::new(f64::from_bits(0x3ff0_0000_0000_0001)).unwrap(),
    }
}
