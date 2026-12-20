use crate::ui;
use std::{env, ffi::OsString, io, os::unix::ffi::OsStrExt, path::PathBuf};

pub enum Target {
    Pick,
    Home,
    Previous,
    Forward,
    Up(usize),
    Path(PathBuf),
}
pub fn parse(verb: &str, args: &[OsString]) -> Result<Target, &'static str> {
    let go = verb == "go";
    match args {
        [] if go => Ok(Target::Pick),
        [] => Ok(Target::Home),
        [word] if word == "-" || go && word == "back" => Ok(Target::Previous),
        [word] if go && word == "forward" => Ok(Target::Forward),
        [word] if go && word == "home" => Ok(Target::Home),
        [word] if go && word == "up" => Ok(Target::Up(1)),
        [word, n] if go && word == "up" => n
            .to_str()
            .and_then(|s| s.parse::<usize>().ok())
            .filter(|n| *n > 0)
            .map(Target::Up)
            .ok_or("Use a positive number of levels, for example 'pplz go up 2'."),
        [word] if word == "--" => Err("Expected a directory after --."),
        [word] if go && word == "to" => Err("Choose a folder after 'to'."),
        [word] if !word.is_empty() => Ok(Target::Path(word.into())),
        [pre, path] if (pre == "--" || go && pre == "to") && !path.is_empty() => {
            Ok(Target::Path(path.into()))
        }
        _ => Err("Expected a single directory. Quote paths with spaces."),
    }
}

pub const SETUP: &str = "To change your shell's directory, enable integration first. Run 'pplz help init' for Bash, Zsh and Fish.";

pub struct History<'a> {
    pub back: &'a OsString,
    pub forward: &'a OsString,
}

pub fn go(target: Target, history: Option<&History>) -> io::Result<()> {
    let history = history.ok_or_else(|| io::Error::other(SETUP))?;
    let direction = match target {
        Target::Previous => b'B',
        Target::Forward => b'F',
        _ => b'N',
    };
    let path = match target {
        Target::Pick => {
            if !ui::interactive() {
                return Err(io::Error::other(
                    "The folder picker needs a terminal. Use 'pplz go to PATH' instead.",
                ));
            }
            let Some(path) = ui::pick_directory()? else {
                return Ok(());
            };
            path
        }
        Target::Home => {
            env::home_dir().ok_or_else(|| io::Error::other("Cannot find your home directory."))?
        }
        Target::Previous | Target::Forward => {
            let (dest, which) = if direction == b'B' {
                (history.back, "back")
            } else {
                (history.forward, "forward")
            };
            if dest.is_empty() {
                return Err(io::Error::other(format!(
                    "Cannot go {which}. There is no more history in this shell."
                )));
            }
            dest.into()
        }
        Target::Up(n) => {
            let mut path = env::current_dir()?;
            for _ in 0..n {
                if !path.pop() {
                    break;
                }
            }
            path
        }
        Target::Path(p) => p,
    };
    let absolute = path
        .canonicalize()
        .map_err(|e| io::Error::new(e.kind(), format!("{}: {e}", path.display())))?;
    if !absolute.is_dir() {
        return Err(io::Error::other(format!(
            "{} is not a folder.",
            path.display()
        )));
    }
    // The shell captures fd 3 separately from help, command output and UI.
    // A final slash protects trailing newlines from command substitution.
    let mut bytes = vec![direction];
    bytes.extend_from_slice(absolute.as_os_str().as_bytes());
    if !bytes.ends_with(b"/") {
        bytes.push(b'/')
    }
    // SAFETY: write borrows this live slice. The shell owns descriptor 3.
    let n = unsafe { libc::write(3, bytes.as_ptr().cast(), bytes.len()) };
    if n < 0 {
        return Err(io::Error::last_os_error());
    }
    if n as usize != bytes.len() {
        return Err(io::Error::other(
            "Could not send the full directory to the shell.",
        ));
    }
    Ok(())
}
