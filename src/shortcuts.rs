use crate::{help, navigation};
use std::{
    collections::BTreeSet,
    env,
    ffi::OsString,
    fs,
    io::{self, Error, Write},
    os::unix::{fs::OpenOptionsExt, process::CommandExt},
    path::PathBuf,
    process::Command,
};

fn directory() -> io::Result<PathBuf> {
    env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| env::home_dir().map(|p| p.join(".config")))
        .map(|p| p.join("pplz/aliases"))
        .ok_or_else(|| Error::other("Cannot find your configuration directory."))
}

pub(crate) fn valid(name: &str) -> bool {
    let first = name.split(' ').next().unwrap_or_default();
    !help::commands().any(|cmd| cmd == first)
        && first != "remove"
        && name.split(' ').all(|word| {
            !matches!(word, "go" | "run")
                && word.starts_with(|c: char| c.is_ascii_lowercase())
                && word
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
        })
}

pub(crate) fn names() -> io::Result<BTreeSet<String>> {
    let entries = match fs::read_dir(directory()?) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(BTreeSet::new()),
        result => result?,
    };
    let mut names = BTreeSet::new();
    for entry in entries {
        let entry = entry?;
        if entry.file_type()?.is_file()
            && let Ok(name) = entry.file_name().into_string()
            && valid(&name)
        {
            names.insert(name);
        }
    }
    Ok(names)
}

pub fn complete(prefix: &[&str], out: &mut impl Write) -> io::Result<()> {
    let mut next = BTreeSet::new();
    for name in names()? {
        let words: Vec<_> = name.split(' ').collect();
        if let Some([word, ..]) = words.strip_prefix(prefix) {
            next.insert(word.to_string());
        }
    }
    for word in next {
        writeln!(out, "{word}")?;
    }
    Ok(())
}

fn name_of(args: &[OsString]) -> Option<String> {
    let name = args
        .iter()
        .map(|s| s.to_str())
        .collect::<Option<Vec<_>>>()?
        .join(" ");
    valid(&name).then_some(name)
}

// NUL separates arguments, preserving spaces, quotes and non-UTF-8 paths.
pub(crate) fn load(name: &str) -> io::Result<Vec<OsString>> {
    use std::os::unix::ffi::OsStrExt;
    let data = fs::read(directory()?.join(name))?;
    let Some(data) = data.strip_suffix(&[0]) else {
        return Err(Error::other("Incomplete alias file."));
    };
    Ok(data
        .split(|b| *b == 0)
        .map(|s| std::ffi::OsStr::from_bytes(s).to_owned())
        .collect())
}

pub fn manage(args: &[OsString]) -> io::Result<()> {
    let mut out = io::stdout().lock();
    if args.is_empty() || args == ["list"] {
        let names = names()?;
        if names.is_empty() {
            writeln!(out, "No aliases yet. Try 'pplz help alias'.")?;
        }
        for name in names {
            write!(out, "pplz {name} →")?;
            for arg in load(&name)? {
                write!(out, " {arg:?}")?;
            }
            writeln!(out)?;
        }
        return Ok(());
    }
    let invalid = || {
        Error::other(
            "Choose a new lowercase name outside the built-in commands. See 'pplz help alias'.",
        )
    };
    let dir = directory()?;
    if let [verb, rest @ ..] = args
        && verb == "remove"
    {
        let name = name_of(rest).ok_or_else(invalid)?;
        fs::remove_file(dir.join(&name))
            .map_err(|e| Error::new(e.kind(), format!("Cannot remove 'pplz {name}': {e}")))?;
        return writeln!(out, "Removed 'pplz {name}'.");
    }
    let index = args
        .iter()
        .position(|a| a == "go" || a == "run")
        .ok_or_else(|| {
            Error::other(
                "Use 'pplz alias NAME go FOLDER' or 'pplz alias NAME run PROGRAM [ARGS...]'.",
            )
        })?;
    let name = name_of(&args[..index]).ok_or_else(invalid)?;
    let mut target = args[index..].to_vec();
    match target.as_mut_slice() {
        [kind, path] if kind == "go" && !path.is_empty() => {
            let dest = fs::canonicalize(&*path)
                .map_err(|e| Error::new(e.kind(), format!("{path:?}: {e}")))?;
            if !dest.is_dir() {
                return Err(Error::other("Choose an existing folder."));
            }
            *path = dest.into_os_string();
        }
        [kind, program, ..] if kind == "run" && !program.is_empty() => {}
        _ => {
            return Err(Error::other(
                "Expected a folder after go or a program after run.",
            ));
        }
    }
    let mut data = Vec::new();
    for arg in target {
        data.extend_from_slice(arg.as_encoded_bytes());
        data.push(0);
    }
    fs::create_dir_all(&dir)?;
    let path = dir.join(&name);
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&path)
        .map_err(|e| {
            if e.kind() == io::ErrorKind::AlreadyExists {
                Error::other(format!(
                    "'pplz {name}' already exists. Use 'pplz alias remove {name}' first."
                ))
            } else {
                e
            }
        })?;
    if let Err(e) = file.write_all(&data) {
        let _ = fs::remove_file(path);
        return Err(e);
    }
    writeln!(out, "Saved 'pplz {name}'.")
}

// The shell only puts navigation commands inside a command substitution.
// External programs need the caller's original stdin, stdout and job control.
pub fn is_folder(args: &[OsString]) -> bool {
    name_of(args)
        .and_then(|name| load(&name).ok())
        .is_some_and(|target| matches!(target.as_slice(), [kind, _] if kind == "go"))
}

pub fn invoke(args: &[OsString], history: Option<&navigation::History>) -> io::Result<()> {
    let unknown = || Error::other("Unknown command. Try 'pplz help' or 'pplz alias list'.");
    let name = name_of(args).ok_or_else(unknown)?;
    let target = load(&name).map_err(|e| {
        if e.kind() == io::ErrorKind::NotFound {
            unknown()
        } else {
            e
        }
    })?;
    match target.as_slice() {
        [kind, path] if kind == "go" => {
            navigation::go(navigation::Target::Path(path.into()), history)
        }
        [kind, program, rest @ ..] if kind == "run" => {
            if history.is_some() {
                return Err(Error::other("Alias changed. Run the command again."));
            }
            let err = Command::new(program).args(rest).exec();
            Err(Error::new(
                err.kind(),
                format!("Cannot run {program:?}: {err}"),
            ))
        }
        _ => Err(Error::other("Invalid alias file.")),
    }
}
