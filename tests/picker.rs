// Exercise the actual menu through a terminal, including changes to input mode.
use std::{
    fs::{self, File},
    io::{Read, Write},
    os::fd::{AsRawFd, FromRawFd},
    path::PathBuf,
    process::{Child, Command},
    time::{Duration, Instant},
};

struct Menu {
    child: Child,
    terminal: File,
    dir: PathBuf,
    pending: Vec<u8>,
}
impl Drop for Menu {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = fs::remove_dir_all(&self.dir);
    }
}
impl Menu {
    fn start(mut command: Command, case: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("pplz-picker-{case}-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        fs::create_dir(dir.join("out")).unwrap();
        fs::write(dir.join("café notes.txt"), "contents").unwrap();
        fs::write(dir.join(".secret"), "hidden value").unwrap();
        let (mut master, mut slave) = (-1, -1);
        // SAFETY: openpty initializes two owned descriptors on success.
        let (terminal, tty) = unsafe {
            assert_eq!(
                libc::openpty(
                    &mut master,
                    &mut slave,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut()
                ),
                0
            );
            (File::from_raw_fd(master), File::from_raw_fd(slave))
        };
        let child = command
            .env("TERM", "xterm-256color")
            .env("XDG_CONFIG_HOME", dir.join(".config"))
            .env_remove("PPLZ_PLAIN")
            .env_remove("NO_COLOR")
            .current_dir(&dir)
            .stdin(tty.try_clone().unwrap())
            .stdout(tty.try_clone().unwrap())
            .stderr(tty)
            .spawn()
            .unwrap();
        Self {
            child,
            terminal,
            dir,
            pending: vec![],
        }
    }
    fn send(&mut self, keys: &str) {
        self.terminal.write_all(keys.as_bytes()).unwrap()
    }
    fn expect(&mut self, text: &str) {
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            if let Some(i) = self
                .pending
                .windows(text.len())
                .position(|w| w == text.as_bytes())
            {
                self.pending.drain(..i + text.len());
                return;
            }
            let mut fd = libc::pollfd {
                fd: self.terminal.as_raw_fd(),
                events: libc::POLLIN,
                revents: 0,
            };
            // SAFETY: fd is a single initialized poll descriptor.
            let ready = unsafe { libc::poll(&mut fd, 1, 100) };
            assert!(
                Instant::now() < deadline,
                "Waiting for {text}: {}",
                String::from_utf8_lossy(&self.pending)
            );
            if ready > 0 {
                let mut buf = [0; 4096];
                let n = self.terminal.read(&mut buf).unwrap();
                assert_ne!(n, 0);
                self.pending.extend_from_slice(&buf[..n]);
            }
        }
    }
}
#[test]
fn browse_copy_read_and_cancel() {
    let mut menu = Menu::start(Command::new(env!("CARGO_BIN_EXE_pplz")), "picker");
    menu.expect("\x1b[1;36m❯\x1b[0m");
    menu.expect("\x1b[1;34m▸\x1b[0m");
    menu.expect("\x1b[90m·\x1b[0m");
    menu.expect("\x1b[1;33m!\x1b[0m");
    menu.expect("\x1b[95m?\x1b[0m");
    menu.expect("q  quit");
    menu.send("\r");
    menu.expect("Mode  Owner Group Other");
    menu.expect("r read");
    menu.expect("Enter for menu");
    menu.send("\r");
    menu.expect("q  quit");
    menu.send("jjjj?");
    menu.expect("pplz copy");
    menu.expect("Press any key to return");
    menu.send(" ");
    menu.expect("q  quit");
    menu.send("\r");
    menu.expect("Choose an item");
    menu.send("/FÉ\r\r");
    menu.expect("Use this folder");
    menu.send("\x1b[B\x1b[C\r");
    menu.expect("Enter for menu");
    assert_eq!(
        fs::read_to_string(menu.dir.join("out/café notes.txt")).unwrap(),
        "contents"
    );
    menu.send("\r");
    menu.expect("q  quit");
    menu.send("kkk\r");
    menu.expect("Choose a file");
    menu.send("\r\x1b[D.");
    menu.expect(".secret");
    menu.send("j\r");
    menu.expect("hidden value");
    menu.expect("Enter for menu");
    menu.send("\r");
    menu.expect("q  quit");
    menu.send("jjjj?");
    menu.expect("pplz move");
    menu.expect("Press any key to return");
    menu.send(" ");
    menu.expect("q  quit");
    menu.send("\r");
    menu.expect("Choose an item");
    menu.send("j\r");
    menu.expect("Choose destination");
    menu.send("\x1b");
    menu.expect("q  quit");
    assert!(menu.dir.join("café notes.txt").exists());
}

#[test]
fn shell_picker_changes_parent_and_supports_history() {
    for (shell, flags, init) in [
        (
            "bash",
            &["--noprofile", "--norc"][..],
            r#"eval "$(pplz init bash)""#,
        ),
        ("zsh", &["-f"][..], r#"eval "$(pplz init zsh)""#),
        ("fish", &["--no-config"][..], "pplz init fish | source"),
    ] {
        if Command::new(shell).arg("--version").output().is_err() {
            continue;
        }
        let mut command = Command::new(shell);
        let bin = std::path::Path::new(env!("CARGO_BIN_EXE_pplz"))
            .parent()
            .unwrap();
        command.args(flags).arg("-c").arg(format!("{init}; pplz go; echo chosen=$PWD; pplz; echo back=$PWD; pplz; echo forward=$PWD; pplz go; echo cancelled=$PWD; pplz"))
            .env("PATH",format!("{}:{}",bin.display(),std::env::var("PATH").unwrap())).env_remove("BASH_ENV");
        let mut menu = Menu::start(command, shell);
        let dir = menu.dir.canonicalize().unwrap();
        let path = dir.display();
        menu.expect("Go here");
        menu.send("j\r\r");
        menu.expect(&format!("chosen={path}/out"));
        menu.expect("q  quit");
        menu.send("kk\r");
        menu.expect(&format!("back={path}\r"));
        menu.expect("q  quit");
        menu.send("k\r");
        menu.expect(&format!("forward={path}/out"));
        menu.expect("Go here");
        menu.send("\x1b");
        menu.expect(&format!("cancelled={path}/out"));
        menu.expect("q  quit");
        menu.send("kkk\r");
        menu.expect("Go here");
        menu.send("\x1b[Dk\r");
        menu.expect("pplz go to");
    }
}

#[test]
fn manage_folder_and_program_aliases() {
    let mut m = Menu::start(Command::new(env!("CARGO_BIN_EXE_pplz")), "aliases");
    let aliases = m.dir.join(".config/pplz/aliases");
    m.expect("q  quit");
    m.send("kkkk?");
    m.expect("pplz alias");
    m.send(" \r");
    m.expect("0 saved");
    m.send("\r");
    m.expect("Alias name");
    m.send("code\r");
    m.expect("Use this folder");
    m.send("j\r\r");
    m.expect("Saved 'pplz code'");
    m.expect("Enter for aliases");
    m.send("\r");
    m.expect("1 saved");
    assert_eq!(
        fs::read(aliases.join("code")).unwrap(),
        format!(
            "go\0{}\0",
            m.dir.canonicalize().unwrap().join("out").display()
        )
        .as_bytes()
    );
    m.send("j\r");
    m.expect("Alias name");
    m.send("open notes\r");
    m.expect("Program,");
    m.send("touch\r");
    m.expect("Save alias");
    m.send("jjj\r");
    m.expect("One argument");
    m.send("never created\r");
    m.expect("Undo last argument");
    m.send("jj\r");
    m.expect("Choose a file");
    m.send("j\r");
    m.expect("Undo last argument");
    m.send("\r");
    m.expect("Saved 'pplz open notes'");
    m.expect("Enter for aliases");
    m.send("\r");
    m.expect("2 saved");
    m.send("jj\r");
    m.expect("touch 'never created'");
    m.expect("Remove this alias?");
    m.send("\r");
    m.expect("2 saved");
    assert!(aliases.join("open notes").exists());
    assert!(!m.dir.join("never created").exists());
    m.send("\r");
    m.expect("Remove this alias?");
    m.send("y\r");
    m.expect("Removed 'pplz open notes'");
    m.expect("Enter for aliases");
    m.send("\r");
    m.expect("1 saved");
    assert!(!aliases.join("open notes").exists());
    m.send("q");
    m.expect("q  quit");
}
