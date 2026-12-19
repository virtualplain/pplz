mod listing;
mod transfer;
use crate::{
    parser::{Intent, Permission},
    platform,
};
use std::{
    env,
    fs::{self, File, FileTimes},
    io::{self, BufRead, IsTerminal, Write},
    os::unix::{ffi::OsStrExt, fs::PermissionsExt},
    path::Path,
    time::SystemTime,
};

fn context(path: &Path, e: io::Error) -> io::Error {
    io::Error::new(e.kind(), format!("{}: {e}", path.display()))
}
pub fn run(intent: Intent) -> io::Result<()> {
    let mut out = io::stdout().lock();
    match intent {
        Intent::List(options) => listing::list(options, &mut out),
        Intent::Where => writeln!(out, "{}", env::current_dir()?.display()),
        Intent::Say(words) => {
            for (i, word) in words.iter().enumerate() {
                if i > 0 {
                    out.write_all(b" ")?
                }
                out.write_all(word.as_bytes())?;
            }
            writeln!(out)
        }
        Intent::Read(files, numbered) => {
            let mut n = 0;
            for path in files {
                let mut file = File::open(&path).map_err(|e| context(&path, e))?;
                if numbered {
                    let mut reader = io::BufReader::new(file);
                    let mut line = Vec::new();
                    while reader.read_until(b'\n', &mut line)? != 0 {
                        n += 1;
                        write!(out, "{n}\t")?;
                        out.write_all(&line)?;
                        line.clear();
                    }
                } else {
                    io::copy(&mut file, &mut out)?;
                }
            }
            Ok(())
        }
        Intent::Create(paths, folder) => paths
            .iter()
            .try_for_each(|p| create(p, folder).map_err(|e| context(p, e))),
        Intent::Touch { paths, create } => {
            let now = SystemTime::now();
            let times = FileTimes::new().set_accessed(now).set_modified(now);
            paths.iter().try_for_each(|p| {
                let file = match File::open(p) {
                    Err(e) if create && e.kind() == io::ErrorKind::NotFound => File::create_new(p),
                    other => other,
                };
                file.and_then(|f| f.set_times(times))
                    .map_err(|e| context(p, e))
            })
        }
        Intent::Make(paths, mode) => paths
            .iter()
            .try_for_each(|p| permissions(p, mode).map_err(|e| context(p, e))),
        Intent::Transfer {
            action,
            sources,
            dest,
            overwrite,
            folder,
        } => transfer::run(action, sources, dest, overwrite, folder),
        Intent::Delete {
            paths,
            permanent,
            folder,
        } => {
            for p in &paths {
                validate(p, folder).map_err(|e| context(p, e))?;
            }
            for p in paths {
                let res = if !permanent {
                    platform::trash(&p)
                } else if p.symlink_metadata()?.is_dir() {
                    fs::remove_dir_all(&p)
                } else {
                    fs::remove_file(&p)
                };
                res.map_err(|e| context(&p, e))?;
            }
            Ok(())
        }
    }
}
fn create(path: &Path, folder: bool) -> io::Result<()> {
    if path.as_os_str().is_empty() {
        return Err(io::Error::other("Expected a path."));
    }
    if folder {
        return fs::create_dir_all(path);
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?
    }
    File::create_new(path).map(|_| ())
}
fn permissions(path: &Path, mode: Permission) -> io::Result<()> {
    let meta = path.symlink_metadata()?;
    if meta.is_symlink() {
        return Err(io::Error::other(
            "Specify the actual target instead of a symbolic link.",
        ));
    }
    let old = meta.permissions().mode() & 0o7777;
    let new = match mode {
        Permission::Executable => old | 0o100,
        Permission::Writable => old | 0o200,
        Permission::ReadOnly => old & !0o222,
        Permission::Private => old & 0o700,
        Permission::Exact(n) => n,
    };
    fs::set_permissions(path, fs::Permissions::from_mode(new))
}
fn validate(path: &Path, folder: bool) -> io::Result<()> {
    let meta = path.symlink_metadata()?;
    if folder && !meta.is_dir() {
        return Err(io::Error::other("Expected a folder."));
    }
    if meta.is_dir() {
        let real = path.canonicalize()?;
        let home = env::home_dir().and_then(|p| p.canonicalize().ok());
        if env::current_dir()?.canonicalize()?.starts_with(&real)
            || home.is_some_and(|p| p.starts_with(&real))
        {
            return Err(io::Error::other(
                "Refusing to remove or move your home, current folder or their ancestors.",
            ));
        }
    }
    Ok(())
}
