use std::{
    fs,
    os::unix::fs::{PermissionsExt, symlink},
    path::PathBuf,
    process::{Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
};

struct Sandbox(PathBuf);
impl Sandbox {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "pplz-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn invoke(&self, argv: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_pplz"))
            .current_dir(&self.0)
            .env("XDG_CONFIG_HOME", self.0.join("config"))
            .env("XDG_DATA_HOME", self.0.join("data"))
            .args(argv)
            .output()
            .unwrap()
    }
    fn ok(&self, argv: &[&str]) -> String {
        let o = self.invoke(argv);
        assert!(
            o.status.success(),
            "{argv:?}: {}",
            String::from_utf8_lossy(&o.stderr)
        );
        assert!(o.stderr.is_empty());
        String::from_utf8(o.stdout).unwrap()
    }
    fn fails(&self, argv: &[&str]) {
        let o = self.invoke(argv);
        assert!(!o.status.success(), "{argv:?}");
        assert!(!o.stderr.is_empty());
    }
    fn write(&self, name: &str, data: &str) {
        fs::write(self.0.join(name), data).unwrap()
    }
}
impl Drop for Sandbox {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap()
    }
}
#[test]
fn plain_output() {
    let t = Sandbox::new();
    assert!(t.ok(&[]).contains("pplz list"));
    assert_eq!(
        t.ok(&["whereami"]).trim(),
        t.0.canonicalize().unwrap().to_str().unwrap()
    );
    assert_eq!(t.ok(&["say", "hello", "$HOME"]), "hello $HOME\n");
    t.write("notes here", "one\ntwo\n");
    t.write("more", "three");
    assert_eq!(
        t.ok(&[
            "read",
            "notes here",
            "and",
            "more",
            "with",
            "line",
            "numbers"
        ]),
        "1\tone\n2\ttwo\n3\tthree"
    );
    assert_eq!(t.ok(&["read", "more"]), "three");
}
#[test]
fn list_filter_sort() {
    let t = Sandbox::new();
    t.ok(&["create", "folder", "dir/sub"]);
    t.write("dir/.secret", "");
    t.write("dir/a", "a");
    t.write("dir/z", "zzz");
    assert_eq!(
        t.ok(&["list", "files", "in", "dir", "by", "size"]),
        "z\na\n"
    );
    assert_eq!(t.ok(&["list", "hidden", "files", "in", "dir"]), ".secret\n");
    assert_eq!(t.ok(&["list", "folders", "in", "dir"]), "sub\n");
    assert_eq!(
        t.ok(&["list", "everything", "in", "dir"]),
        ".secret\na\nsub\nz\n"
    );
}
#[test]
fn create_and_touch() {
    let t = Sandbox::new();
    t.ok(&["create", "file", "dir/a"]);
    t.write("dir/a", "keep");
    t.fails(&["create", "file", "dir/a"]);
    let f = fs::File::open(t.0.join("dir/a")).unwrap();
    f.set_modified(std::time::UNIX_EPOCH).unwrap();
    t.ok(&["update", "timestamp", "dir/a"]);
    assert!(f.metadata().unwrap().modified().unwrap() > std::time::UNIX_EPOCH);
    assert_eq!(t.ok(&["read", "dir/a"]), "keep");
}
#[test]
fn copy_move_and_rename() {
    let t = Sandbox::new();
    t.write("a", "hello");
    t.write("b", "world");
    t.ok(&["create", "folder", "to"]);
    t.ok(&["copy", "a", "b", "to", "to"]);
    t.ok(&["rename", "to/a", "to", "new name"]);
    t.ok(&["move", "to/new name", "to", "moved"]);
    assert_eq!(t.ok(&["read", "moved", "and", "to/b"]), "helloworld");
    assert!(!t.0.join("to/new name").exists());
    t.fails(&["rename", "a", "to", "to/c"]);
}
#[test]
fn prevent_overwrites() {
    let t = Sandbox::new();
    t.write("a", "original");
    t.write("b", "keep");
    for verb in ["move", "copy", "rename"] {
        t.fails(&[verb, "a", "to", "b"]);
        t.fails(&["--overwrite", verb, "a", "to", "a"]);
    }
    assert_eq!(t.ok(&["read", "b"]), "keep");
    t.ok(&["--overwrite", "copy", "a", "to", "b"]);
    assert_eq!(t.ok(&["read", "b"]), "original");
    t.ok(&["create", "folder", "dir"]);
    t.ok(&["create", "folder", "dest"]);
    t.write("dir/a", "other");
    t.fails(&["move", "a", "dir/a", "to", "dest"]);
    assert!(t.0.join("a").exists());
}
#[test]
fn recursive_copy_preserves_links() {
    let t = Sandbox::new();
    t.ok(&["create", "file", "src/data"]);
    symlink("..", t.0.join("src/loop")).unwrap();
    t.fails(&["copy", "src", "to", "src/inside"]);
    t.ok(&["copy", "folder", "src", "to", "backup"]);
    assert_eq!(
        fs::read_link(t.0.join("backup/loop")).unwrap(),
        PathBuf::from("..")
    );
    t.ok(&["delete", "permanently", "folder", "backup"]);
    assert!(t.0.join("src/data").exists());
}
#[test]
fn deletion_guards() {
    let t = Sandbox::new();
    t.write("file", "keep");
    t.fails(&["delete", "permanently", "folder", "file"]);
    t.fails(&["delete", "permanently", "file", "missing"]);
    t.fails(&["delete", "permanently", "."]);
    assert_eq!(t.ok(&["read", "file"]), "keep");
    t.ok(&["delete", "permanently", "file"]);
    assert!(!t.0.join("file").exists());
}
#[test]
fn mode_changes() {
    let t = Sandbox::new();
    t.write("a", "");
    t.ok(&["set", "permissions", "644", "on", "a"]);
    for (name, mode) in [
        ("executable", 0o744),
        ("read-only", 0o544),
        ("writable", 0o744),
        ("private", 0o700),
    ] {
        t.ok(&["make", "a", name]);
        assert_eq!(
            fs::metadata(t.0.join("a")).unwrap().permissions().mode() & 0o777,
            mode
        );
    }
    t.fails(&["set", "permissions", "999", "on", "a"]);
}
#[cfg(target_os = "linux")]
#[test]
fn trash_records_and_collision() {
    let t = Sandbox::new();
    for content in ["first", "second"] {
        t.write("my file", content);
        t.ok(&["delete", "my file"]);
    }
    assert_eq!(
        t.ok(&[
            "read",
            "data/Trash/files/my file",
            "and",
            "data/Trash/files/my file.1"
        ]),
        "firstsecond"
    );
    assert!(
        t.ok(&["read", "data/Trash/info/my file.trashinfo"])
            .contains("/my%20file\nDeletionDate=")
    );
}

#[test]
fn gnu_aliases_for_output_and_listing() {
    let t = Sandbox::new();
    t.write("first", "one\n");
    t.write("second", "two\n");
    t.write(".hidden", "x");
    assert_eq!(t.ok(&["ls"]), t.ok(&["list"]));
    assert_eq!(t.ok(&["ls", "-a"]), t.ok(&["list", "all"]));
    assert_eq!(t.ok(&["ls", "-S", "."]), t.ok(&["list", "by", "size"]));
    let long = t.ok(&["ls", "-lah"]);
    assert!(long.contains(".hidden") && !long.contains('\x1b'));
    assert_eq!(
        t.ok(&["cat", "-n", "first", "second"]),
        t.ok(&["read", "first", "and", "second", "with", "line", "numbers"])
    );
    assert_eq!(t.ok(&["pwd"]), t.ok(&["whereami"]));
    assert_eq!(
        t.ok(&["echo", "hello", "there"]),
        t.ok(&["say", "hello", "there"])
    );
}
#[test]
fn gnu_aliases_modify_files() {
    let t = Sandbox::new();
    t.ok(&["mkdir", "-p", "src/nested", "dest"]);
    t.ok(&["touch", "src/a", "src/b"]);
    t.write("src/a", "keep");
    let file = fs::File::open(t.0.join("src/a")).unwrap();
    file.set_modified(std::time::UNIX_EPOCH).unwrap();
    t.ok(&["touch", "src/a"]);
    assert!(file.metadata().unwrap().modified().unwrap() > std::time::UNIX_EPOCH);
    t.ok(&["cp", "src/a", "src/b", "dest"]);
    t.ok(&["mv", "dest/a", "dest/renamed"]);
    t.ok(&["mv", "dest/renamed", "to", "src"]);
    assert_eq!(t.ok(&["cat", "src/renamed"]), "keep");
    t.ok(&["chmod", "640", "src/a", "src/b"]);
    t.ok(&["chmod", "+x", "src/a"]);
    assert_eq!(file.metadata().unwrap().permissions().mode() & 0o777, 0o740);
    t.ok(&["cp", "-r", "src", "backup"]);
    assert!(t.0.join("backup/nested").is_dir());
    t.fails(&["cp", "src/a", "src/b"]);
    t.fails(&["mv", "src/a", "src/b"]);
    t.ok(&["--overwrite", "cp", "src/a", "src/b"]);
    assert_eq!(t.ok(&["read", "src/b"]), "keep");
}
#[test]
fn alias_operands_are_safe() {
    let t = Sandbox::new();
    t.write("victim", "keep");
    t.fails(&["rm", "permanently", "victim"]);
    t.fails(&["rm", "-f", "victim"]);
    t.fails(&["rm", "victim", "-f"]);
    t.fails(&["chmod", "888", "victim"]);
    t.fails(&["touch", "-x"]);
    assert_eq!(t.ok(&["cat", "victim"]), "keep");
    t.ok(&["touch", "--", "-x"]);
    t.ok(&["mv", "--", "-x", "folder"]);
    assert!(t.0.join("folder").exists());
    for cmd in ["cat", "cp", "mv", "rm", "mkdir", "touch", "chmod"] {
        t.fails(&[cmd])
    }
}
#[cfg(target_os = "linux")]
#[test]
fn rm_uses_trash_even_for_keyword_names() {
    let t = Sandbox::new();
    t.write("permanently", "first");
    t.write("folder", "second");
    t.ok(&["rm", "permanently", "folder"]);
    assert_eq!(
        t.ok(&[
            "cat",
            "data/Trash/files/permanently",
            "data/Trash/files/folder"
        ]),
        "firstsecond"
    );
}

#[test]
fn help_for_every_command_and_alias() {
    let t = Sandbox::new();
    let overview = t.ok(&["help"]);
    for flag in ["-h", "--help"] {
        assert_eq!(t.ok(&[flag]), overview);
    }
    for topic in [
        "list",
        "ls",
        "read",
        "cat",
        "copy",
        "cp",
        "move",
        "mv",
        "rename",
        "delete",
        "rm",
        "create",
        "create file",
        "create folder",
        "mkdir",
        "touch",
        "update",
        "update timestamp",
        "whereami",
        "pwd",
        "say",
        "echo",
        "make",
        "set",
        "set permissions",
        "chmod",
    ] {
        let parts: Vec<_> = topic.split_whitespace().collect();
        let mut request = vec!["help"];
        request.extend_from_slice(&parts);
        let page = t.ok(&request);
        assert!(
            page.contains("Usage") && page.contains("Examples") && !page.contains('\x1b'),
            "{topic}"
        );
        for flag in ["-h", "--help"] {
            let mut args = parts.clone();
            args.push(flag);
            assert_eq!(t.ok(&args), page, "{topic}");
        }
    }
    assert!(t.ok(&["help", "help"]).contains("Examples"));
    t.fails(&["help", "create", "unknown"]);
    t.fails(&["help", "unknown"]);
    let invalid = t.invoke(&["copy", "a"]);
    assert!(String::from_utf8_lossy(&invalid.stderr).contains("pplz help copy"));
}

#[test]
fn help_does_not_execute_and_respects_literal_operands() {
    let t = Sandbox::new();
    t.write("keep", "original");
    t.write("--help", "literal");
    assert!(
        t.ok(&["delete", "permanently", "keep", "--help"])
            .contains("Trash")
    );
    assert!(t.ok(&["--overwrite", "cp", "--help"]).contains("Usage"));
    assert!(t.ok(&["mkdir", "-h"]).contains("Examples"));
    assert!(!t.0.join("-h").exists());
    assert_eq!(t.ok(&["read", "keep"]), "original");
    assert_eq!(t.ok(&["cat", "--", "--help"]), "literal");
    assert_eq!(t.ok(&["echo", "--", "-h"]), "-h\n");
}

#[test]
fn piped_permissions_are_opt_in_and_plain() {
    let t = Sandbox::new();
    t.write("notes", "hello");
    t.ok(&["chmod", "640", "notes"]);
    assert_eq!(t.ok(&["ls"]), "notes\n");
    let long = t.ok(&["ls", "-l"]);
    assert!(long.starts_with("0640  rw-r-----  "));
    assert!(long.ends_with("   notes\n"));
    assert!(!long.contains('\x1b'));
}

#[test]
fn navigation_needs_integration_but_help_does_not() {
    let t = Sandbox::new();
    for command in ["go", "cd", "init", "completions"] {
        assert!(t.ok(&[command, "--help"]).contains("Usage"));
    }
    let err = t.invoke(&["go", "home"]);
    assert!(!err.status.success());
    assert!(String::from_utf8_lossy(&err.stderr).contains("pplz help init"));
    t.fails(&["init", "unknown"]);
    t.fails(&["go", "up", "0"]);
    t.fails(&["go", "up", "-1"]);
    t.fails(&["go", "to"]);
}

#[test]
fn completion_vocabulary() {
    let t = Sandbox::new();
    let root = t.ok(&["__complete"]);
    for cmd in [
        "list",
        "ls",
        "cat",
        "read",
        "copy",
        "cp",
        "mv",
        "move",
        "rename",
        "delete",
        "rm",
        "create",
        "touch",
        "mkdir",
        "whereami",
        "pwd",
        "make",
        "chmod",
        "set",
        "say",
        "echo",
        "update",
        "go",
        "cd",
        "init",
        "completions",
        "help",
    ] {
        assert!(root.lines().any(|s| s == cmd), "{cmd}");
    }
    for (prefix, word) in [
        ("go to", "@dirs"),
        ("read", "@files"),
        ("make file", "executable"),
        ("set permissions 644", "on"),
        ("list files by", "size"),
        ("go", "forward"),
        ("help create", "folder"),
        ("--overwrite", "cp"),
        ("ls", "-a"),
        ("init", "fish"),
    ] {
        let mut args = vec!["__complete"];
        args.extend(prefix.split_whitespace());
        assert!(t.ok(&args).lines().any(|s| s == word), "{prefix}");
    }
}

#[test]
fn saved_aliases_are_exact_and_preserve_arguments() {
    let t = Sandbox::new();
    t.ok(&[
        "alias", "open", "straddle", "run", "printf", "<%s>", "a b", "$(pwd)", "",
    ]);
    assert_eq!(t.ok(&["open", "straddle"]), "<a b><$(pwd)><>");
    t.fails(&["open"]);
    t.fails(&["open", "straddle", "extra"]);
    t.fails(&["alias", "open", "straddle", "go", "."]);
    assert!(t.ok(&["alias", "list"]).contains("open straddle"));
    assert!(t.ok(&["__complete"]).lines().any(|s| s == "open"));
    assert!(
        t.ok(&["__complete", "open"])
            .lines()
            .any(|s| s == "straddle")
    );
    assert_eq!(
        t.ok(&["__complete", "alias", "remove", "open"]),
        "straddle\n"
    );
    t.ok(&["alias", "remove", "open", "straddle"]);
    t.fails(&["open", "straddle"]);
    assert!(!t.ok(&["__complete"]).lines().any(|s| s == "open"));
}
#[test]
fn alias_validation_and_navigation() {
    let t = Sandbox::new();
    for name in [
        "ls",
        "set",
        "alias",
        "help",
        "../escape",
        "bad;name",
        "--version",
        "__shell",
    ] {
        t.fails(&["alias", name, "go", "."]);
    }
    t.fails(&["alias", "bad", "run"]);
    t.fails(&["alias", "bad", "go", "missing"]);
    t.ok(&["alias", "code", "go", "."]);
    assert!(String::from_utf8_lossy(&t.invoke(&["code"]).stderr).contains("pplz help init"));
    t.ok(&["alias", "fail", "run", "sh", "-c", "exit 17"]);
    assert_eq!(t.invoke(&["fail"]).status.code(), Some(17));
}
