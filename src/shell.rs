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
        format!("{init}\n{completions}")
    } else {
        completions.to_owned()
    })
}

// Only fixed words and path kinds cross this interface. The invoking shell
// completes filenames itself, including its own quoting and escaping.
pub fn complete(args: &[OsString]) -> io::Result<()> {
    let words: Vec<_> = args.iter().map(|s| s.to_str().unwrap_or("")).collect();
    let mut out = io::stdout().lock();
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
