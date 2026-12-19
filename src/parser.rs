mod aliases;
use std::{ffi::OsString, path::PathBuf};

#[derive(Default)]
pub struct Listing {
    pub path: PathBuf,
    pub visibility: Visibility,
    pub kind: Kind,
    pub sort: Sort,
    pub long: bool,
}
#[derive(Default)]
pub enum Visibility {
    #[default]
    Normal,
    All,
    Hidden,
}
#[derive(Default)]
pub enum Kind {
    #[default]
    Any,
    Files,
    Folders,
}
#[derive(Default)]
pub enum Sort {
    #[default]
    Name,
    Size,
    Date,
}
#[derive(Clone, Copy)]
pub enum Permission {
    Executable,
    ReadOnly,
    Writable,
    Private,
    Exact(u32),
}
pub enum Action {
    Copy,
    Move,
    Rename,
}
pub enum Intent {
    List(Listing),
    Read(Vec<PathBuf>, bool),
    Transfer {
        action: Action,
        sources: Vec<PathBuf>,
        dest: PathBuf,
        overwrite: bool,
        folder: bool,
    },
    Delete {
        paths: Vec<PathBuf>,
        permanent: bool,
        folder: bool,
    },
    Create(Vec<PathBuf>, bool),
    Touch {
        paths: Vec<PathBuf>,
        create: bool,
    },
    Where,
    Say(Vec<OsString>),
    Make(Vec<PathBuf>, Permission),
}
type Args<'a> = &'a [OsString];
fn take(args: &mut Args<'_>, word: &str) -> bool {
    if args.first().is_some_and(|s| s == word) {
        *args = &args[1..];
        true
    } else {
        false
    }
}
fn paths(args: Args) -> Result<Vec<PathBuf>, &'static str> {
    if args.is_empty() || args.iter().any(|a| a.is_empty()) {
        return Err("Expected a nonempty path.");
    }
    Ok(args.iter().map(PathBuf::from).collect())
}
fn octal(arg: &OsString) -> Result<Permission, &'static str> {
    let mode = arg.to_str().unwrap_or("");
    if !(3..=4).contains(&mode.len()) || !mode.bytes().all(|b| matches!(b, b'0'..=b'7')) {
        return Err("Use three or four octal digits, such as 755.");
    }
    Ok(Permission::Exact(u32::from_str_radix(mode, 8).unwrap()))
}
fn list(mut a: Args, mut l: Listing) -> Result<Intent, &'static str> {
    if take(&mut a, "all") || take(&mut a, "everything") {
        l.visibility = Visibility::All
    } else if take(&mut a, "hidden") {
        l.visibility = Visibility::Hidden
    }
    if take(&mut a, "files") {
        l.kind = Kind::Files
    } else if take(&mut a, "folders") {
        l.kind = Kind::Folders
    }
    if take(&mut a, "in") {
        l.path = a.first().ok_or("Expected a directory after 'in'.")?.into();
        a = &a[1..];
    }
    if take(&mut a, "by") {
        l.sort = if take(&mut a, "size") {
            Sort::Size
        } else if take(&mut a, "date") {
            Sort::Date
        } else if take(&mut a, "name") {
            Sort::Name
        } else {
            return Err("Sort by name, size or date.");
        };
    }
    if !a.is_empty() {
        return Err("Try 'pplz list files in PATH by size'.");
    }
    Ok(Intent::List(l))
}
pub fn parse(mut args: Args) -> Result<Intent, &'static str> {
    let overwrite = take(&mut args, "--overwrite");
    let (verb, mut a) = args.split_first().ok_or("Expected a command.")?;
    let verb = verb.to_str().unwrap_or("");
    if overwrite && !matches!(verb, "copy" | "move" | "rename" | "cp" | "mv") {
        return Err("--overwrite requires copy (cp), move (mv) or rename.");
    }
    Ok(match verb {
        "list" => {
            return list(
                a,
                Listing {
                    path: ".".into(),
                    ..Default::default()
                },
            );
        }
        "ls" | "cat" | "cp" | "mv" | "rm" | "mkdir" | "touch" | "chmod" => {
            return aliases::parse(verb, a, overwrite);
        }
        "whereami" | "pwd" if a.is_empty() => Intent::Where,
        "say" | "echo" => {
            take(&mut a, "--");
            Intent::Say(a.to_vec())
        }
        "read" => {
            let numbered = a.len() >= 4 && a[a.len() - 3..] == ["with", "line", "numbers"];
            if numbered {
                a = &a[..a.len() - 3]
            }
            if a.len() % 2 == 0 || a.iter().skip(1).step_by(2).any(|s| s != "and") {
                return Err("Try 'pplz read FILE and FILE'.");
            }
            Intent::Read(a.iter().step_by(2).map(PathBuf::from).collect(), numbered)
        }
        "copy" | "move" | "rename" => {
            let [src @ .., to, dest] = a else {
                return Err("Expected SOURCE to DEST.");
            };
            if to != "to" || dest.is_empty() {
                return Err("Expected SOURCE to DEST.");
            }
            let mut src = src;
            let folder = src.len() > 1 && take(&mut src, "folder");
            let action = match verb {
                "copy" => Action::Copy,
                "move" => Action::Move,
                _ => {
                    if src.len() != 1
                        || std::path::Path::new(dest).file_name() != Some(dest.as_os_str())
                    {
                        return Err("Rename needs one source and a new name without directories.");
                    }
                    Action::Rename
                }
            };
            Intent::Transfer {
                action,
                sources: paths(src)?,
                dest: dest.into(),
                overwrite,
                folder,
            }
        }
        "delete" => {
            let permanent = take(&mut a, "permanently");
            let folder = take(&mut a, "folder");
            Intent::Delete {
                paths: paths(a)?,
                permanent,
                folder,
            }
        }
        "create" if a.len() == 2 && (a[0] == "file" || a[0] == "folder") => {
            Intent::Create(paths(&a[1..])?, a[0] == "folder")
        }
        "update" if a.len() == 2 && a[0] == "timestamp" => Intent::Touch {
            paths: paths(&a[1..])?,
            create: false,
        },
        "make" if a.len() == 2 => Intent::Make(
            paths(&a[..1])?,
            match a[1].to_str() {
                Some("executable") => Permission::Executable,
                Some("read-only") => Permission::ReadOnly,
                Some("writable") => Permission::Writable,
                Some("private") => Permission::Private,
                _ => return Err("Choose executable, read-only, writable or private."),
            },
        ),
        "set" if a.len() == 4 && a[0] == "permissions" && a[2] == "on" => {
            Intent::Make(paths(&a[3..])?, octal(&a[1])?)
        }
        _ => return Err("Unrecognized command or missing arguments."),
    })
}
