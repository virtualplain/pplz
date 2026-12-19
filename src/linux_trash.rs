use super::{rename_new, timestamp};
use std::{
    env, fs,
    io::{self, Write},
    os::unix::{
        ffi::OsStrExt,
        fs::{DirBuilderExt, MetadataExt, OpenOptionsExt},
    },
    path::{Path, PathBuf},
    time::SystemTime,
};

// freedesktop.org home trash. Never unlink a source if a mount cannot
// be renamed into the home trash.
pub fn trash(path: &Path) -> io::Result<()> {
    let data = env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| {
            env::var_os("HOME")
                .map(PathBuf::from)
                .filter(|p| p.is_absolute())
                .map(|p| p.join(".local/share"))
        })
        .ok_or_else(|| io::Error::other("Cannot locate home trash."))?;
    let root = data.join("Trash");
    let files = root.join("files");
    let info = root.join("info");
    for dir in [&root, &files, &info] {
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(dir)?;
        let meta = fs::symlink_metadata(dir)?;
        // SAFETY: geteuid has no preconditions.
        if !meta.is_dir() || meta.uid() != unsafe { libc::geteuid() } || meta.mode() & 0o077 != 0 {
            return Err(io::Error::other(
                "Trash directory must be private and owned by you.",
            ));
        }
    }
    let name = path
        .file_name()
        .ok_or_else(|| io::Error::other("Missing name"))?;
    let original = std::path::absolute(path)?
        .parent()
        .unwrap()
        .canonicalize()?
        .join(name);
    if original.starts_with(root.canonicalize()?) {
        return Err(io::Error::other("Already in Trash."));
    }
    let mut encoded = String::new();
    for &b in original.as_os_str().as_bytes() {
        if b.is_ascii_alphanumeric() || b"/-_.~".contains(&b) {
            encoded.push(b as char)
        } else {
            encoded.push_str(&format!("%{b:02X}"))
        }
    }
    let date = timestamp(SystemTime::now())?;
    for i in 0..10000 {
        let mut item = name.to_owned();
        if i > 0 {
            item.push(format!(".{i}"))
        }
        let dest = files.join(&item);
        item.push(".trashinfo");
        let record = info.join(item);
        let mut f = match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&record)
        {
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            other => other?,
        };
        let result = writeln!(f, "[Trash Info]\nPath={encoded}\nDeletionDate={date}")
            .and_then(|_| f.sync_all())
            .and_then(|_| rename_new(&original, &dest));
        if let Err(e) = result {
            let _ = fs::remove_file(record);
            if e.kind() == io::ErrorKind::AlreadyExists {
                continue;
            }
            return Err(e);
        }
        return Ok(());
    }
    Err(io::Error::other("Cannot allocate a unique trash entry."))
}
