mod aliases;
mod picker;
mod symbol;
use crate::navigation::{self, History};
use crate::{
    commands,
    parser::{self, Intent},
};
use picker::Mode;
use std::{
    env,
    ffi::OsString,
    io::{self, IsTerminal, Read, Write},
};
pub use symbol::Symbol;

pub fn rich() -> bool {
    env::var_os("TERM").is_none_or(|v| v != "dumb") && env::var_os("PPLZ_PLAIN").is_none()
}
pub fn interactive() -> bool {
    rich() && io::stdin().is_terminal() && io::stdout().is_terminal() && io::stderr().is_terminal()
}
pub fn clean(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    for c in text.chars() {
        if c.is_control() {
            result.extend(c.escape_default());
        } else {
            result.push(c);
        }
    }
    result
}
fn paint(code: &str, s: &str) -> String {
    if env::var_os("NO_COLOR").is_some() || !rich() {
        s.to_owned()
    } else {
        format!("\x1b[{code}m{s}\x1b[0m")
    }
}
pub fn accent(s: &str) -> String {
    paint("1;36", s)
}
pub fn error(e: impl std::fmt::Display) {
    if rich() && io::stderr().is_terminal() {
        eprintln!("{} pplz  {}", Symbol::Error, clean(&e.to_string()))
    } else {
        eprintln!("pplz: {e}")
    }
}
fn warning(label: &str) -> io::Result<String> {
    if rich() {
        eprint!("{} ", Symbol::Warning);
    }
    prompt(label)
}
fn prompt(label: &str) -> io::Result<String> {
    eprint!("{} ", accent(label));
    io::stderr().flush()?;
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    Ok(input.trim_end_matches(['\n', '\r']).to_owned())
}
fn targets(paths: &[std::path::PathBuf]) -> String {
    match paths {
        [path] => path.display().to_string(),
        many => format!("{} items", many.len()),
    }
}
pub fn execute(intent: Intent) -> io::Result<()> {
    let message = match &intent {
        Intent::Create(path, _) => Some(format!("Created {}", targets(path))),
        Intent::Make(path, _) => Some(format!("Updated permissions on {}", targets(path))),
        Intent::Touch { paths, .. } => Some(format!("Updated timestamps on {}", targets(paths))),
        Intent::Transfer {
            action,
            dest,
            sources,
            ..
        } => {
            let verb = match action {
                parser::Action::Copy => "Copied",
                parser::Action::Move => "Moved",
                parser::Action::Rename => "Renamed",
            };
            Some(format!("{verb} {} → {}", targets(sources), dest.display()))
        }
        Intent::Delete {
            paths, permanent, ..
        } => {
            if *permanent && io::stdin().is_terminal() && io::stderr().is_terminal() {
                for path in paths {
                    eprintln!("  {}", clean(&path.to_string_lossy()))
                }
                if warning("Permanently delete these items? Type yes to confirm:")? != "yes" {
                    eprintln!("Cancelled.");
                    return Ok(());
                }
            }
            Some(format!(
                "{} {} item(s)",
                if *permanent {
                    "Permanently deleted"
                } else {
                    "Moved to Trash:"
                },
                paths.len()
            ))
        }
        _ => None,
    };
    commands::run(intent)?;
    // Show even an unterminated final line before prompting on stderr.
    io::stdout().flush()?;
    if let Some(msg) = message
        && io::stderr().is_terminal()
        && rich()
    {
        eprintln!("{} {}", Symbol::Success, clean(&msg));
    }
    Ok(())
}

struct Entry {
    icon: Symbol,
    title: &'static str,
    fields: &'static [Field],
}
enum Field {
    Word(&'static str),
    Pick(Mode),
    Text(&'static str),
}
use Field::{Pick, Text, Word};
const MENU: &[Entry] = &[
    Entry {
        icon: Symbol::Folder,
        title: "List this folder",
        fields: &[Word("list")],
    },
    Entry {
        icon: Symbol::File,
        title: "Read a file",
        fields: &[Word("read"), Pick(Mode::File)],
    },
    Entry {
        icon: Symbol::File,
        title: "Create a file",
        fields: &[Word("create"), Word("file"), Pick(Mode::Create("file"))],
    },
    Entry {
        icon: Symbol::Folder,
        title: "Create a folder",
        fields: &[Word("create"), Word("folder"), Pick(Mode::Create("folder"))],
    },
    Entry {
        icon: Symbol::File,
        title: "Copy",
        fields: &[
            Word("copy"),
            Pick(Mode::Item),
            Word("to"),
            Pick(Mode::Destination),
        ],
    },
    Entry {
        icon: Symbol::File,
        title: "Move",
        fields: &[
            Word("move"),
            Pick(Mode::Item),
            Word("to"),
            Pick(Mode::Destination),
        ],
    },
    Entry {
        icon: Symbol::File,
        title: "Rename",
        fields: &[
            Word("rename"),
            Pick(Mode::Item),
            Word("to"),
            Text("New name"),
        ],
    },
    Entry {
        icon: Symbol::Warning,
        title: "Move to Trash",
        fields: &[Word("delete"), Pick(Mode::Item)],
    },
    Entry {
        icon: Symbol::File,
        title: "Change permissions",
        fields: &[
            Word("make"),
            Pick(Mode::Item),
            Text("executable / read-only / writable / private"),
        ],
    },
    Entry {
        icon: Symbol::File,
        title: "Update timestamp",
        fields: &[Word("update"), Word("timestamp"), Pick(Mode::Item)],
    },
    Entry {
        icon: Symbol::Folder,
        title: "Show current path",
        fields: &[Word("whereami")],
    },
    Entry {
        icon: Symbol::File,
        title: "Say something",
        fields: &[Word("say"), Text("Text")],
    },
    Entry {
        icon: Symbol::Link,
        title: "Manage aliases",
        fields: &[Word("alias")],
    },
    Entry {
        icon: Symbol::Folder,
        title: "Go to a folder",
        fields: &[Word("go"), Word("to"), Pick(Mode::Navigate)],
    },
    Entry {
        icon: Symbol::Folder,
        title: "Go back",
        fields: &[Word("go"), Word("back")],
    },
    Entry {
        icon: Symbol::Folder,
        title: "Go forward",
        fields: &[Word("go"), Word("forward")],
    },
];
struct Screen(libc::termios);
impl Screen {
    fn enter() -> io::Result<Self> {
        let mut attrs = std::mem::MaybeUninit::uninit();
        // SAFETY: stdin is a terminal, and tcgetattr initializes attrs on success.
        let old = unsafe {
            if libc::tcgetattr(0, attrs.as_mut_ptr()) != 0 {
                return Err(io::Error::last_os_error());
            }
            attrs.assume_init()
        };
        let mut raw = old;
        raw.c_lflag &= !(libc::ICANON | libc::ECHO | libc::ISIG);
        raw.c_cc[libc::VMIN] = 0;
        raw.c_cc[libc::VTIME] = 1; // Allow a lone Escape key to time out.
        // SAFETY: raw was initialized by tcgetattr.
        if unsafe { libc::tcsetattr(0, libc::TCSANOW, &raw) } != 0 {
            return Err(io::Error::last_os_error());
        }
        let screen = Self(old);
        write!(io::stderr(), "\x1b[?1049h\x1b[?25l")?;
        Ok(screen)
    }
}
impl Drop for Screen {
    fn drop(&mut self) {
        // SAFETY: restore the previously read terminal settings.
        unsafe {
            libc::tcsetattr(0, libc::TCSANOW, &self.0);
        }
        let _ = write!(io::stderr(), "\x1b[?25h\x1b[?1049l");
    }
}
#[derive(PartialEq, Eq)]
enum Key {
    Up,
    Down,
    Left,
    Right,
    Enter,
    Escape,
    Byte(u8),
    Unicode(char),
    Other,
}
fn key() -> io::Result<Key> {
    let mut input = io::stdin().lock();
    let mut byte = [0];
    while input.read(&mut byte)? == 0 {
        if !io::stdin().is_terminal() {
            return Ok(Key::Escape);
        }
    }
    Ok(match byte[0] {
        3 | 4 => Key::Escape,
        b'\n' | b'\r' => Key::Enter,
        27 => {
            let mut seq = [0; 2];
            match input.read_exact(&mut seq) {
                Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => return Ok(Key::Escape),
                other => other?,
            }
            match seq {
                [b'[' | b'O', b'A'] => Key::Up,
                [b'[' | b'O', b'B'] => Key::Down,
                [b'[' | b'O', b'C'] => Key::Right,
                [b'[' | b'O', b'D'] => Key::Left,
                _ => Key::Other,
            }
        }
        first @ 0xc2..=0xf4 => {
            let len = first.leading_ones() as usize;
            let mut bytes = [first; 4];
            if input.read_exact(&mut bytes[1..len]).is_err() {
                return Ok(Key::Other);
            }
            std::str::from_utf8(&bytes[..len])
                .ok()
                .and_then(|s| s.chars().next())
                .filter(|c| !c.is_control())
                .map_or(Key::Other, Key::Unicode)
        }
        b => Key::Byte(b),
    })
}
fn dimensions() -> (usize, usize) {
    terminal_size(libc::STDERR_FILENO)
}
pub fn terminal_size(fd: libc::c_int) -> (usize, usize) {
    let mut size = libc::winsize {
        ws_row: 0,
        ws_col: 0,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    // SAFETY: TIOCGWINSZ writes one winsize to the supplied pointer.
    unsafe {
        libc::ioctl(fd, libc::TIOCGWINSZ, &mut size);
    }
    (
        if size.ws_row == 0 {
            24
        } else {
            size.ws_row as usize
        },
        if size.ws_col == 0 {
            80
        } else {
            size.ws_col as usize
        },
    )
}
fn select(index: &mut usize) -> io::Result<bool> {
    let _screen = Screen::enter()?;
    loop {
        let count = dimensions().0.saturating_sub(7).clamp(1, MENU.len());
        let start = index.saturating_sub(count / 2).min(MENU.len() - count);
        let mut frame = format!(
            "\x1b[H\x1b[2J\n  {}   {}\n\n",
            accent("pplz"),
            "What would you like to do?"
        );
        for (n, item) in MENU.iter().enumerate().skip(start).take(count) {
            frame += &item.icon.row(item.title, n == *index);
        }
        frame += &format!(
            "\n  ↑ ↓  choose    Enter  select    {}  help    q  quit",
            Symbol::Help
        );
        eprint!("{frame}");
        match key()? {
            Key::Byte(b'q') | Key::Escape => return Ok(false),
            Key::Enter => return Ok(true),
            Key::Byte(b'?') => {
                let words: Vec<OsString> = MENU[*index]
                    .fields
                    .iter()
                    .filter_map(|field| {
                        if let Word(word) = field {
                            Some(word.into())
                        } else {
                            None
                        }
                    })
                    .collect();
                let name = crate::help::command(&words);
                if let Some(page) = crate::help::page(name) {
                    eprint!("\x1b[H\x1b[2J{page}\n\n  Press any key to return");
                    key()?;
                }
            }
            Key::Up | Key::Byte(b'k') => *index = (*index + MENU.len() - 1) % MENU.len(),
            Key::Down | Key::Byte(b'j') => *index = (*index + 1) % MENU.len(),
            _ => continue,
        }
    }
}

fn collect(item: &Entry) -> io::Result<Option<Vec<OsString>>> {
    let mut args = Vec::<OsString>::new();
    for field in item.fields {
        match field {
            Word(word) => args.push(word.into()),
            Text(label) => {
                let value = prompt(&format!("{label} (blank cancels) ›"))?;
                if value.is_empty() {
                    return Ok(None);
                }
                args.push(value.into())
            }
            Pick(mode) => {
                let Some(path) = picker::pick(item.title, *mode)? else {
                    return Ok(None);
                };
                eprintln!("  {} {}", Symbol::Success, clean(&path.to_string_lossy()));
                args.push(path.into_os_string())
            }
        }
    }
    Ok(Some(args))
}

pub fn pick_directory() -> io::Result<Option<std::path::PathBuf>> {
    picker::pick("Go", Mode::Navigate)
}
fn command_line(args: &[OsString]) -> String {
    args.iter()
        .map(|a| {
            let s = a.to_string_lossy();
            if s.chars()
                .all(|c| c.is_ascii_alphanumeric() || "._/-".contains(c))
            {
                s.into_owned()
            } else {
                format!("'{}'", s.replace('\'', "'\"'\"'"))
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn menu(history: Option<&History>) -> io::Result<()> {
    let mut index = 0;
    while select(&mut index)? {
        let item = &MENU[index];
        if matches!(item.fields.first(), Some(Word("alias"))) {
            if let Err(e) = aliases::manage() {
                error(e);
                prompt("Enter for menu ›")?;
            }
            continue;
        }
        eprintln!("\n{}  {}", item.icon, accent(item.title));
        if matches!(item.fields.first(), Some(Word("go"))) && history.is_none() {
            error(navigation::SETUP);
            prompt("Enter for menu ›")?;
            continue;
        }
        let args = match collect(item) {
            Ok(Some(args)) => args,
            Ok(None) => continue,
            Err(e) => {
                error(e);
                prompt("Enter for menu ›")?;
                continue;
            }
        };
        if args.first().is_some_and(|verb| verb == "delete")
            && warning("Move the selected item to Trash? [y/N]")?.to_lowercase() != "y"
        {
            continue;
        }
        let command = command_line(&args);
        eprintln!("{}", accent(&clean(&format!("$ pplz {command}"))));
        if args[0] == "go" {
            let target = navigation::parse("go", &args[1..]).map_err(io::Error::other)?;
            match navigation::go(target, history) {
                Ok(()) => return Ok(()),
                Err(e) => error(e),
            }
        } else {
            match parser::parse(&args) {
                Ok(intent) => {
                    if let Err(e) = execute(intent) {
                        error(e)
                    }
                }
                Err(e) => error(e),
            }
        }
        if prompt("\nEnter for menu  /  q to quit ›")? == "q" {
            break;
        }
    }
    Ok(())
}
