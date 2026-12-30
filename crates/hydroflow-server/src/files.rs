use std::{
    fs::File,
    io,
    os::unix::{fs::MetadataExt, io::AsFd},
    path::{Component, Path},
};

use rustix::fs::{Mode, OFlags, open, openat};

const READ: OFlags = OFlags::RDONLY
    .union(OFlags::CLOEXEC)
    .union(OFlags::NOFOLLOW);

pub fn open_directory(path: &Path) -> io::Result<File> {
    Ok(open(path, READ | OFlags::DIRECTORY, Mode::empty())?.into())
}

pub fn open_directory_at(parent: impl AsFd, path: &Path) -> io::Result<File> {
    Ok(openat(parent, path, READ | OFlags::DIRECTORY, Mode::empty())?.into())
}

pub fn open_regular(root: &Path, relative: &Path) -> io::Result<File> {
    open_regular_at(&open_directory(root)?, relative)
}

/// Open each component relative to an already opened directory. NOFOLLOW and
/// NONBLOCK also reject symlinks and avoid waiting on a replacement FIFO.
pub fn open_regular_at(root: &File, relative: &Path) -> io::Result<File> {
    let mut directory = root.try_clone()?;
    let mut components = relative.components().peekable();
    while let Some(Component::Normal(name)) = components.next() {
        if components.peek().is_none() {
            let file = File::from(openat(
                &directory,
                name,
                READ | OFlags::NONBLOCK,
                Mode::empty(),
            )?);
            let meta = file.metadata()?;
            if !meta.is_file() || meta.nlink() != 1 {
                return Err(io::Error::other("expected a regular file with one link"));
            }
            return Ok(file);
        }
        directory = open_directory_at(&directory, Path::new(name))?;
    }
    Err(io::Error::other("expected a relative file path"))
}
