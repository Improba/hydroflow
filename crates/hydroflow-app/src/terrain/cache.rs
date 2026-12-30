use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::Path,
    process::{self, Command, Stdio},
    sync::atomic::{AtomicU64, Ordering},
    thread,
    time::{Duration, Instant},
};

use hydroflow_geo::ign::RegisteredTile;
use rustix::{
    fs::{AtFlags, CWD, Mode, OFlags, linkat, mkdirat, openat, unlinkat},
    io::Errno,
};
use sha2::{Digest, Sha256};

const DIR_FLAGS: OFlags = OFlags::RDONLY
    .union(OFlags::DIRECTORY)
    .union(OFlags::NOFOLLOW)
    .union(OFlags::CLOEXEC);
const FILE_FLAGS: OFlags = OFlags::RDONLY
    .union(OFlags::NONBLOCK)
    .union(OFlags::NOFOLLOW)
    .union(OFlags::CLOEXEC);
const PRIVATE_DIR: Mode = Mode::from_raw_mode(0o700);
const REQUEST_INTERVAL: Duration = Duration::from_secs(1);
static FILE_SEQUENCE: AtomicU64 = AtomicU64::new(0);

pub struct RegisteredTerrainCache {
    root: File,
    allow_network: bool,
    last_request: Option<Instant>,
}

impl RegisteredTerrainCache {
    pub fn open(root: &Path, allow_network: bool) -> io::Result<Self> {
        if allow_network {
            fs::create_dir_all(root)?;
        }
        let root = openat(CWD, root, DIR_FLAGS, Mode::empty()).map_err(|error| {
            if error == Errno::NOENT && !allow_network {
                io::Error::other(format!(
                    "terrain cache {} is absent; stage registered tiles or use --allow-network",
                    root.display()
                ))
            } else {
                io::Error::other(format!(
                    "cannot open terrain cache {}: {error}",
                    root.display()
                ))
            }
        })?;
        Ok(Self {
            root: File::from(root),
            allow_network,
            last_request: None,
        })
    }

    pub fn read(&mut self, tile: &RegisteredTile) -> io::Result<Vec<u8>> {
        let missing =
            || io::Error::other("tile is absent from the cache; stage it or use --allow-network");
        let (directory, name) = tile
            .path()
            .rsplit_once('/')
            .expect("tile is under the IGN cache tree");
        let mut current = self.root.try_clone()?;
        for component in directory.split('/') {
            current = open_directory(&current, component, self.allow_network).map_err(|error| {
                if error == Errno::NOENT {
                    missing()
                } else {
                    error.into()
                }
            })?;
        }

        match openat(&current, name, FILE_FLAGS, Mode::empty()) {
            Ok(file) => return read_cached_tile(File::from(file), tile),
            Err(Errno::NOENT) if self.allow_network => (),
            Err(Errno::NOENT) => return Err(missing()),
            Err(error) => return Err(error.into()),
        }

        if let Some(last_request) = self.last_request {
            thread::sleep(REQUEST_INTERVAL.saturating_sub(last_request.elapsed()));
        }
        self.last_request = Some(Instant::now());
        let bytes = download(tile)?;
        verify_bytes(tile, &bytes)?;
        match publish(&current, name, &bytes)? {
            true => Ok(bytes),
            false => {
                let existing = openat(&current, name, FILE_FLAGS, Mode::empty())?;
                read_cached_tile(File::from(existing), tile)
            }
        }
    }
}

fn open_directory(parent: &File, name: &str, create: bool) -> rustix::io::Result<File> {
    match openat(parent, name, DIR_FLAGS, Mode::empty()) {
        Err(Errno::NOENT) if create => {
            match mkdirat(parent, name, PRIVATE_DIR) {
                Ok(()) | Err(Errno::EXIST) => (),
                Err(error) => return Err(error),
            }
            openat(parent, name, DIR_FLAGS, Mode::empty()).map(File::from)
        }
        result => result.map(File::from),
    }
}

fn read_cached_tile(file: File, tile: &RegisteredTile) -> io::Result<Vec<u8>> {
    let metadata = file.metadata()?;
    if !metadata.is_file() || metadata.len() != tile.size_bytes() as u64 {
        return Err(io::Error::other(
            "cached tile must be a regular file of the pinned size",
        ));
    }
    let mut bytes = Vec::with_capacity(tile.size_bytes());
    file.take(tile.size_bytes() as u64 + 1)
        .read_to_end(&mut bytes)?;
    // AreaPlan checks this exact buffer against the pin before opening the GeoTIFF.
    Ok(bytes)
}

fn verify_bytes(tile: &RegisteredTile, bytes: &[u8]) -> io::Result<()> {
    if bytes.len() != tile.size_bytes() {
        return Err(io::Error::other(format!(
            "tile has {} bytes, expected {}",
            bytes.len(),
            tile.size_bytes()
        )));
    }
    let actual = format!("{:x}", Sha256::digest(bytes));
    let expected = tile.sha256().as_str();
    if actual != expected {
        return Err(io::Error::other(format!(
            "tile SHA-256 mismatch: expected {expected}, received {actual}"
        )));
    }
    Ok(())
}

fn publish(directory: &File, name: &str, bytes: &[u8]) -> io::Result<bool> {
    let (temporary, mut file) = Temporary::create(directory)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    match linkat(
        directory,
        temporary.name.as_str(),
        directory,
        name,
        AtFlags::empty(),
    ) {
        Ok(()) => (),
        Err(Errno::EXIST) => return Ok(false),
        Err(error) => return Err(error.into()),
    }
    drop(temporary);
    directory.sync_all()?;
    Ok(true)
}

struct Temporary<'a> {
    directory: &'a File,
    name: String,
}

impl<'a> Temporary<'a> {
    fn create(directory: &'a File) -> io::Result<(Self, File)> {
        let flags = OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::CLOEXEC;
        loop {
            let sequence = FILE_SEQUENCE.fetch_add(1, Ordering::Relaxed);
            let name = format!(".terrain-{}-{sequence}.part", process::id());
            match openat(directory, name.as_str(), flags, Mode::from_raw_mode(0o600)) {
                Ok(file) => return Ok((Self { directory, name }, File::from(file))),
                Err(Errno::EXIST) => continue,
                Err(error) => return Err(error.into()),
            }
        }
    }
}

impl Drop for Temporary<'_> {
    fn drop(&mut self) {
        let _ = unlinkat(self.directory, self.name.as_str(), AtFlags::empty());
    }
}

fn download(tile: &RegisteredTile) -> io::Result<Vec<u8>> {
    let size = tile.size_bytes();
    // Only the catalogue can construct a RegisteredTile. The URL is the exact
    // allowlisted HTTPS request. --disable must be the first option.
    let mut child = Command::new("curl")
        .args([
            "--disable",
            "--silent",
            "--show-error",
            "--fail",
            "--proto",
            "=https",
            "--max-redirs",
            "0",
            "--connect-timeout",
            "10",
            "--max-time",
            "120",
            "--max-filesize",
            &size.to_string(),
            "--write-out",
            "%{http_code}",
            "--",
            tile.url(),
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|error| io::Error::other(format!("could not start curl: {error}")))?;
    let mut response = Vec::with_capacity(size + 3);
    let read = child
        .stdout
        .take()
        .expect("curl stdout is piped")
        .take(size as u64 + 4)
        .read_to_end(&mut response);
    if read.is_err() || response.len() > size + 3 {
        let _ = child.kill();
    }
    let status = child.wait()?;
    read?;
    if !status.success() {
        return Err(io::Error::other(format!("IGN request failed ({status})")));
    }
    if !response.ends_with(b"200") {
        return Err(io::Error::other(
            "IGN request did not return HTTP 200; redirects are refused",
        ));
    }
    response.truncate(response.len() - 3);
    Ok(response)
}
