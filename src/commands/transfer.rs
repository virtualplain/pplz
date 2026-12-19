use super::*;
use crate::parser::Action;
use std::{
    os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, symlink},
    path::PathBuf,
};

pub(super) fn run(
    action: Action,
    sources: Vec<PathBuf>,
    dest: PathBuf,
    overwrite: bool,
    folder: bool,
) -> io::Result<()> {
    let into = !matches!(action, Action::Rename) && dest.is_dir();
    if sources.len() > 1 && !into {
        return Err(io::Error::other(
            "Multiple sources need an existing destination folder.",
        ));
    }
    let mut plan = vec![];
    for src in sources {
        let meta = src.symlink_metadata().map_err(|e| context(&src, e))?;
        if !matches!(action, Action::Copy) {
            validate(&src, folder).map_err(|e| context(&src, e))?
        }
        if folder && !meta.is_dir() {
            return Err(context(&src, io::Error::other("Expected a folder.")));
        }
        let target = if into {
            dest.join(
                src.file_name()
                    .ok_or_else(|| io::Error::other("Expected a source name."))?,
            )
        } else if matches!(action, Action::Rename) {
            src.with_file_name(&dest)
        } else {
            dest.clone()
        };
        if plan.iter().any(|(_, p)| p == &target) {
            return Err(context(
                &target,
                io::Error::other("Two sources have the same destination."),
            ));
        }
        match target.symlink_metadata() {
            Ok(existing) => {
                if existing.ino() == meta.ino() && existing.dev() == meta.dev() {
                    return Err(context(
                        &src,
                        io::Error::other("Source and destination are the same."),
                    ));
                }
                if !overwrite || existing.is_dir() || meta.is_dir() {
                    return Err(context(
                        &target,
                        io::Error::other(
                            "Already exists. Choose a new name or use --overwrite for files.",
                        ),
                    ));
                }
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(context(&target, e)),
        }
        if meta.is_dir() {
            let parent = target
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
                .unwrap_or(Path::new("."));
            if parent.canonicalize()?.starts_with(src.canonicalize()?) {
                return Err(io::Error::other("Cannot place a folder inside itself."));
            }
        }
        plan.push((src, target));
    }
    for (src, target) in plan {
        let result = if matches!(action, Action::Copy) {
            copy(&src, &target, overwrite)
        } else if overwrite {
            fs::rename(&src, &target)
        } else {
            platform::rename_new(&src, &target)
        };
        result.map_err(|e| context(&target, e))?;
    }
    Ok(())
}

// Stage the complete copy beside the destination, then publish it in one rename.
fn copy(src: &Path, dst: &Path, overwrite: bool) -> io::Result<()> {
    let parent = dst
        .parent()
        .ok_or_else(|| io::Error::other("Expected a destination name."))?;
    for i in 0..100 {
        let stage = parent.join(format!(".pplz-{}-{i}", std::process::id()));
        match fs::DirBuilder::new().mode(0o700).create(&stage) {
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            other => other?,
        }
        let item = stage.join("item");
        let result = copy_tree(src, &item).and_then(|_| {
            if overwrite {
                fs::rename(&item, dst)
            } else {
                platform::rename_new(&item, dst)
            }
        });
        let _ = fs::remove_dir_all(&stage);
        return result;
    }
    Err(io::Error::other("Cannot create a staging directory."))
}
fn copy_tree(src: &Path, dst: &Path) -> io::Result<()> {
    let meta = src.symlink_metadata()?;
    if meta.is_symlink() {
        return symlink(fs::read_link(src)?, dst);
    }
    if meta.is_dir() {
        fs::create_dir(dst)?;
        for child in fs::read_dir(src)? {
            let child = child?;
            copy_tree(&child.path(), &dst.join(child.file_name()))?;
        }
    } else if meta.is_file() {
        let mut input = File::open(src)?;
        let mut output = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(dst)?;
        io::copy(&mut input, &mut output)?;
    } else {
        return Err(context(
            src,
            io::Error::other("Cannot copy a special file."),
        ));
    }
    fs::set_permissions(
        dst,
        fs::Permissions::from_mode(meta.permissions().mode() & 0o777),
    )
}
