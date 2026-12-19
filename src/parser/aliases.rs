// Parse the familiar spellings into the same intents as the English commands.
// In particular, never feed rm operands through the "delete permanently" grammar.
use super::{
    Action, Args, Intent, Listing, Permission, Sort, Visibility, list, octal, paths, take,
};
use std::os::unix::ffi::OsStrExt;

pub(super) fn parse(verb: &str, mut a: Args, overwrite: bool) -> Result<Intent, &'static str> {
    let mut listing = Listing {
        path: ".".into(),
        ..Default::default()
    };
    let mut numbered = false;
    let mut literal = false;
    while let Some(arg) = a.first() {
        if take(&mut a, "--") {
            literal = true;
            break;
        }
        let bytes = arg.as_bytes();
        if !bytes.starts_with(b"-") || bytes.len() == 1 {
            break;
        }
        for flag in &bytes[1..] {
            match (verb, flag) {
                ("ls", b'a' | b'A') => listing.visibility = Visibility::All,
                ("ls", b'S') => listing.sort = Sort::Size,
                ("ls", b't') => listing.sort = Sort::Date,
                ("ls", b'l') => listing.long = true,
                ("ls", b'h') => {} // Sizes already use human-readable units.
                ("cat", b'n') => numbered = true,
                ("cp" | "rm", b'r' | b'R') | ("mkdir", b'p') => {} // Already recursive.
                _ => return Err("Unsupported option. Use -- before a path starting with '-'."),
            }
        }
        a = &a[1..];
    }
    if !literal && a.iter().any(|s| s.as_bytes().starts_with(b"-")) {
        return Err("Put options first. Use -- before paths starting with '-'.");
    }
    Ok(match verb {
        "ls" => {
            if !literal
                && let Some(first) = a.first()
                && matches!(
                    first.to_str(),
                    Some("all" | "everything" | "hidden" | "files" | "folders" | "in" | "by")
                )
            {
                return list(a, listing);
            }
            match a {
                [] => {}
                [dir] => listing.path = dir.into(),
                _ => return Err("Try 'pplz ls [DIRECTORY]'."),
            }
            Intent::List(listing)
        }
        "cat" => Intent::Read(paths(a)?, numbered),
        "cp" | "mv" => {
            let [sources @ .., dest] = a else {
                return Err("Expected SOURCE DEST.");
            };
            let mut sources = sources;
            if !literal && sources.len() > 1 && sources.last().is_some_and(|p| p == "to") {
                sources = &sources[..sources.len() - 1]
            }
            if dest.is_empty() {
                return Err("Expected a destination.");
            }
            Intent::Transfer {
                action: if verb == "cp" {
                    Action::Copy
                } else {
                    Action::Move
                },
                sources: paths(sources)?,
                dest: dest.into(),
                overwrite,
                folder: false,
            }
        }
        "rm" => Intent::Delete {
            paths: paths(a)?,
            permanent: false,
            folder: false,
        },
        "mkdir" => Intent::Create(paths(a)?, true),
        "touch" => Intent::Touch {
            paths: paths(a)?,
            create: true,
        },
        "chmod" => {
            let (mode, files) = a.split_first().ok_or("Expected MODE PATH.")?;
            let mode = match mode.to_str() {
                Some("+x" | "u+x") => Permission::Executable,
                Some("u+w") => Permission::Writable,
                Some("a-w") => Permission::ReadOnly,
                _ => octal(mode)?,
            };
            Intent::Make(paths(files)?, mode)
        }
        _ => return Err("Unrecognized command or missing arguments."),
    })
}
