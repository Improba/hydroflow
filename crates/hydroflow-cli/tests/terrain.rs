use std::{
    fs::{self, File},
    os::unix::fs::{PermissionsExt, symlink},
    path::PathBuf,
    process::{self, Command},
    sync::atomic::{AtomicU64, Ordering},
};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);
const TILE: &str = "ign/lidar-hd-mnt/LHD_FXX_1003_6275_MNT_O_0M50_LAMB93_IGN69.tif";

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        loop {
            let number = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir()
                .join(format!("hydroflow-terrain-test-{}-{number}", process::id()));
            match fs::create_dir(&dir) {
                Ok(()) => return Self(dir),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("create test directory: {error}"),
            }
        }
    }

    fn fetch(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_hydroflow"));
        command
            .arg("fetch-terrain")
            .arg(self.0.join("cache"))
            .args(["1003200", "6274400", "1003210", "6274410", "1"])
            .env("PATH", &self.0);
        command
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn default_path_checks_cache_without_creating_it_or_calling_curl() {
    let scratch = Scratch::new();
    let output = scratch.fetch().output().unwrap();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("is absent; stage registered tiles"),
        "{stderr}"
    );
    assert!(!scratch.0.join("cache").exists());
    fs::create_dir(scratch.0.join("cache")).unwrap();
    let output = scratch.fetch().output().unwrap();
    assert!(String::from_utf8_lossy(&output.stderr).contains("tile is absent from the cache"));
}

#[test]
fn rejects_symlink_and_same_size_corruption_without_replacing_either() {
    let scratch = Scratch::new();
    let tile = scratch.0.join("cache").join(TILE);
    fs::create_dir_all(tile.parent().unwrap()).unwrap();
    let foreign = scratch.0.join("foreign");
    File::create(&foreign).unwrap().set_len(16_000_513).unwrap();
    symlink(&foreign, &tile).unwrap();
    let output = scratch.fetch().arg("--allow-network").output().unwrap();
    assert!(!output.status.success());
    assert!(fs::symlink_metadata(&tile).unwrap().is_symlink());
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("Too many levels of symbolic links"),
        "{stderr}"
    );

    fs::remove_file(&tile).unwrap();
    File::create(&tile).unwrap().set_len(16_000_513).unwrap();
    let output = scratch.fetch().arg("--allow-network").output().unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("SHA-256 mismatch"));
    assert_eq!(fs::metadata(&tile).unwrap().len(), 16_000_513);
}

#[test]
fn refuses_a_redirect_response_without_caching_bytes() {
    let scratch = Scratch::new();
    let curl = scratch.0.join("curl");
    fs::write(
        &curl,
        r#"#!/bin/sh
[ "$1" = "--disable" ] || exit 25
pinned=no
while [ "$#" -gt 0 ]; do
    case "$1" in
        --location|-L) exit 26 ;;
        https://data.geopf.fr/wms-r?*BBOX=1002999.75,6274000.25,1003999.75,6275000.25*) pinned=yes ;;
        https:*) exit 27 ;;
    esac
    shift
done
[ "$pinned" = yes ] || exit 28
printf 'redirected302'
"#,
    )
    .unwrap();
    fs::set_permissions(&curl, fs::Permissions::from_mode(0o700)).unwrap();

    let output = scratch.fetch().arg("--allow-network").output().unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("redirects are refused"));
    let tile = scratch.0.join("cache").join(TILE);
    assert_eq!(fs::read_dir(tile.parent().unwrap()).unwrap().count(), 0);
}

#[test]
fn rejects_an_extent_outside_coverage_before_opening_its_cache() {
    let scratch = Scratch::new();
    let cache = scratch.0.join("cache");
    let output = Command::new(env!("CARGO_BIN_EXE_hydroflow"))
        .arg("fetch-terrain")
        .arg(&cache)
        .args([
            "1002999.74",
            "6274400",
            "1003210",
            "6274410",
            "1",
            "--allow-network",
        ])
        .env("PATH", &scratch.0)
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("outside registered"));
    assert!(!cache.exists());
}
