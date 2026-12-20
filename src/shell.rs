use crate::help;
use std::{
    ffi::OsString,
    io::{self, Write},
};

pub fn script(verb: &str, args: &[OsString]) -> Result<String, &'static str> {
    let [shell] = args else {
        return Err("Choose a shell: zsh, bash or fish.");
    };
    let (init, completions) = match shell.to_str() {
        Some("zsh") => (
            include_str!("../shells/init.sh"),
            include_str!("../shells/complete.zsh"),
        ),
        Some("bash") => (
            include_str!("../shells/init.sh"),
            include_str!("../shells/complete.bash"),
        ),
        Some("fish") => (
            include_str!("../shells/init.fish"),
            include_str!("../shells/complete.fish"),
        ),
        _ => return Err("Supported shells are zsh, bash and fish."),
    };
    Ok(if verb == "init" {
        // Folder shortcuts have arbitrary names. Only known non-navigation
        // commands can bypass the shell's directory-change channel.
        let direct = help::commands()
            .filter(|word| !matches!(*word, "go" | "cd"))
            .collect::<Vec<_>>()
            .join(if shell == "fish" { " " } else { "|" });
        let init = init.replace("@DIRECT@", &direct);
        format!("{init}\n{completions}")
    } else {
        completions.to_owned()
    })
}

// Only fixed words, validated alias names and path kinds cross this interface. The invoking shell
// completes filenames itself, including its own quoting and escaping.
pub fn complete(args: &[OsString]) -> io::Result<()> {
    let words: Vec<_> = args.iter().map(|s| s.to_str().unwrap_or("")).collect();
    let mut out = io::stdout().lock();
    match words.as_slice() {
        ["alias", "remove", prefix @ ..] => return crate::shortcuts::complete(prefix, &mut out),
        [first, ..] if help::commands().any(|cmd| cmd == *first) || first.starts_with('-') => {}
        _ => crate::shortcuts::complete(&words, &mut out)?,
    }
    if words.is_empty() || words == ["help"] {
        for word in help::commands() {
            writeln!(out, "{word}")?
        }
        if words.is_empty() {
            writeln!(out, "--help\n-h\n--version\n--overwrite")?
        }
        return Ok(());
    }
    let args = words.strip_prefix(&["--overwrite"]).unwrap_or(&words);
    if args.len() == 1 && args[0] != "help" {
        writeln!(out, "--help\n-h")?
    }
    for word in suggestions(args).split_ascii_whitespace() {
        writeln!(out, "{word}")?
    }
    Ok(())
}
fn suggestions(args: &[&str]) -> &'static str {
    match args {
        [] => "copy cp move mv rename",
        ["init" | "completions"] => "zsh bash fish",
        ["alias"] => "list remove",
        ["alias", .., "go"] => "@dirs",
        ["alias", rest @ ..] if !rest.iter().any(|w| matches!(*w, "go" | "run" | "list")) => {
            "go run"
        }
        ["go"] => "to home up back forward @dirs",
        ["go", "up"] => "1 2 3",
        ["go", "to" | "--"] | ["cd", "--"] => "@dirs",
        ["cd"] => "- @dirs",
        ["create"] | ["help", "create"] => "file folder",
        ["create", "file"] | ["update", "timestamp"] => "@files",
        ["create", "folder"] => "@dirs",
        ["update"] | ["help", "update"] => "timestamp",
        ["set"] | ["help", "set"] => "permissions",
        ["set", "permissions"] => "644 755 600 700",
        ["set", "permissions", _] => "on",
        ["set", "permissions", _, "on"] => "@files",
        ["make"] => "@files",
        ["make", _] => "executable read-only writable private",
        ["chmod"] => "644 755 600 700 +x u+x u+w a-w",
        ["chmod", ..] => "@files",
        ["list"] => "all hidden everything files folders in by",
        ["list", .., "in"] => "@dirs",
        ["list", .., "by"] => "name size date",
        ["list", .., "by", _] => "",
        ["list", "all" | "hidden" | "everything"] => "files folders in by",
        ["list", .., "in", _] => "by",
        ["list", ..] => "in by",
        ["read", .., "with"] => "line",
        ["read", .., "with", "line"] => "numbers",
        ["read", .., "with", "line", "numbers"] => "",
        ["read"] | ["read", .., "and"] => "@files",
        ["read", ..] => "and with",
        ["copy" | "move"] => "folder @files",
        ["rename"] => "@files",
        ["rename", _] => "to",
        ["copy" | "move" | "rename", .., "to"] => "@files",
        ["copy" | "move" | "rename", .., "to", _] => "",
        ["copy" | "move", "folder"] => "@dirs",
        ["copy" | "move", "folder", ..] => "to @dirs",
        ["copy" | "move", ..] => "to @files",
        ["delete"] => "folder permanently @files",
        ["delete", "permanently"] => "folder @files",
        ["delete", "folder", ..] | ["delete", "permanently", "folder", ..] => "@dirs",
        ["delete", ..] => "@files",
        ["ls"] => "-a -A -l -lah -S -t -- @dirs",
        ["ls", ..] => "@dirs",
        ["cat"] => "-n -- @files",
        ["cp" | "rm"] => "-r -R -- @files",
        ["mkdir"] => "-p -- @dirs",
        ["mkdir", ..] => "@dirs",
        ["touch" | "mv"] => "-- @files",
        ["touch" | "cp" | "mv" | "rm" | "cat", ..] => "@files",
        _ => "",
    }
}
