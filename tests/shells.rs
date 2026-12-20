use std::{env, fs, io, process::Command};

fn invoke(shell: &str, flags: &[&str], init: &str, completion: &str) {
    let base = env::temp_dir()
        .canonicalize()
        .unwrap()
        .join(format!("pplz-{shell}-{}", std::process::id()));
    fs::create_dir(&base).unwrap();
    fs::create_dir_all(base.join("a folder/b")).unwrap();
    fs::create_dir(base.join("other")).unwrap();
    fs::write(base.join("file"), "").unwrap();
    let bin = std::path::Path::new(env!("CARGO_BIN_EXE_pplz"))
        .parent()
        .unwrap();
    let script = format!(
        r#"
{init}
pplz go to 'a folder'
pwd
pplz cd b
pwd
pplz go back
pwd
pplz go missing && exit 21
pplz go up 0 && exit 22
pplz go forward
pwd
pplz cd -
pplz go back
pwd
pplz go to file && exit 23
pplz cd other
pplz go forward && exit 24
pwd
pplz go home
pwd
pplz go 'a folder/b'
pplz go up 2
pwd
pplz go --help >/dev/null
pplz say 'still here'
pplz alias code go 'a folder' >/dev/null
pplz code
pwd
pplz go back
pwd
pplz go forward
pwd
pplz alias open straddle run printf '%s\n' 'folder with spaces' >/dev/null
pplz open straddle
{completion}
"#
    );
    let command = Command::new(shell)
        .args(flags)
        .arg("-c")
        .arg(script)
        .env("HOME", &base)
        .env("XDG_CONFIG_HOME", base.join("config"))
        .env(
            "PATH",
            format!("{}:{}", bin.display(), env::var("PATH").unwrap()),
        )
        .env_remove("BASH_ENV")
        .env_remove("CDPATH")
        .current_dir(&base)
        .output();
    fs::remove_dir_all(&base).unwrap();
    let output = match command {
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            eprintln!("{shell} unavailable");
            return;
        }
        result => result.unwrap(),
    };
    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{shell}: {stdout} {stderr}");
    let expected = [
        "a folder",
        "a folder/b",
        "a folder",
        "a folder/b",
        "",
        "other",
        "",
        "",
    ]
    .map(|p| {
        base.join(p)
            .display()
            .to_string()
            .trim_end_matches('/')
            .to_owned()
    });
    let lines: Vec<_> = stdout.lines().collect();
    assert_eq!(&lines[..8], &expected, "{shell}: {stdout} {stderr}");
    assert_eq!(lines[8], "still here");
    assert_eq!(
        lines[9..12],
        [
            expected[0].as_str(),
            expected[4].as_str(),
            expected[0].as_str()
        ],
        "{shell}: {stdout} {stderr}"
    );
    assert_eq!(
        lines[12], "folder with spaces",
        "{shell}: {stdout} {stderr}"
    );
    assert!(
        lines[13..].contains(&"straddle"),
        "{shell}: {stdout} {stderr}"
    );
    assert!(
        lines[9..].contains(&"forward") && lines[9..].contains(&"size"),
        "{shell}: {stdout} {stderr}"
    );
}

#[test]
fn bash() {
    invoke(
        "bash",
        &["--noprofile", "--norc"],
        r#"eval "$(pplz init bash)""#,
        r#"
COMP_WORDS=(pplz open st)
COMP_CWORD=2
_pplz_complete
printf '%s\n' "${COMPREPLY[@]}"
COMP_WORDS=(pplz go fo)
COMP_CWORD=2
_pplz_complete
printf '%s\n' "${COMPREPLY[@]}"
COMP_WORDS=(pplz list files by si)
COMP_CWORD=4
_pplz_complete
printf '%s\n' "${COMPREPLY[@]}"
"#,
    );
}
#[test]
fn zsh() {
    invoke(
        "zsh",
        &["-f"],
        r#"autoload -Uz compinit; compinit -D -i; eval "$(pplz init zsh)""#,
        r#"
[[ ${_comps[pplz]} == _pplz_complete ]] || exit 25
words=(pplz go fo)
CURRENT=3
compadd() { print -rl -- "$@" }
_files() { :; }
_pplz_complete
words=(pplz open st)
_pplz_complete
words=(pplz list files by si)
CURRENT=5
_pplz_complete
"#,
    );
}
#[test]
fn fish() {
    invoke(
        "fish",
        &["--no-config"],
        "pplz init fish | source",
        "complete -C 'pplz open st'; complete -C 'pplz go fo'; complete -C 'pplz list files by si'",
    );
}
