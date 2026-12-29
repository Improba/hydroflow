use super::{Archive, decode_signal, sha256};
use crate::execution::Scratch;
use flate2::{Compression, write::GzEncoder};
use serde_json::{Value, json};
use std::fs;
use std::io::Write;
use std::path::Path;

fn archive(root: &Path) -> Value {
    let dir = root.join("run-01");
    fs::create_dir(&dir).unwrap();
    let files: [(&str, &[u8]); 3] = [
        ("events.jsonl", b""),
        ("series.csv", b"time,value\n0,0\n"),
        ("study.resolved.json", b"{}"),
    ];
    let artefacts: Vec<_> = files
        .into_iter()
        .map(|(path, bytes)| {
            fs::write(dir.join(path), bytes).unwrap();
            json!({"path": path, "kind": "other", "size_bytes": bytes.len(), "sha256": sha256(bytes)})
        })
        .collect();
    let manifest = json!({
        "run_id": "run-01", "state": "completed", "exit_code": 0, "schema_version": 1,
        "resolved_study_sha256": sha256(b"{}"),
        "resources": {"field_bytes": 0},
        "artefacts": artefacts
    });
    fs::write(dir.join("manifest.json"), manifest.to_string()).unwrap();
    manifest
}

fn reject_synthetic(manifest: &Value, root: &Path, reason: &str) {
    let Err(error) = Archive::open(root, manifest, &json!({})) else {
        panic!("archive should have been rejected for {reason}");
    };
    assert!(error.contains(reason), "{error}");
}

#[test]
fn archive_rejects_mismatched_hash_and_unlisted_files() {
    let scratch = Scratch::new().unwrap();
    let response = archive(&scratch.0);
    assert!(Archive::open(&scratch.0, &response, &json!({})).is_ok());
    fs::write(scratch.0.join("run-01/extra"), "unlisted").unwrap();
    reject_synthetic(&response, &scratch.0, "inventory");
    fs::remove_file(scratch.0.join("run-01/extra")).unwrap();
    fs::write(scratch.0.join("run-01/series.csv"), b"time,value\n0,1\n").unwrap();
    reject_synthetic(
        &response,
        &scratch.0,
        "integrity check failed for series.csv",
    );
}

#[test]
fn archive_rejects_symlink_in_place_of_same_manifest_content() {
    use std::os::unix::fs::symlink;

    let scratch = Scratch::new().unwrap();
    let response = archive(&scratch.0);
    let path = scratch.0.join("run-01/study.resolved.json");
    let target = scratch.0.join("study.json");
    fs::rename(&path, &target).unwrap();
    symlink(&target, &path).unwrap();
    reject_synthetic(
        &response,
        &scratch.0,
        "neither a directory nor a regular file",
    );
}

#[test]
fn control_decoding_rejects_wrong_length_nonfinite_values_and_trailing_data() {
    let encode = |values: &[f64]| {
        let mut writer = GzEncoder::new(Vec::new(), Compression::default());
        for value in values {
            writer.write_all(&value.to_le_bytes()).unwrap();
        }
        writer.finish().unwrap()
    };
    let mut data = encode(&[1.0, 2.0]);
    assert_eq!(decode_signal(&data, 2).unwrap(), [1.0, 2.0]);
    assert!(decode_signal(&data, 1).is_err());
    assert!(decode_signal(&data, 3).is_err());
    assert!(decode_signal(&encode(&[f64::NAN]), 1).is_err());
    data.push(0);
    assert!(decode_signal(&data, 2).is_err());
}
