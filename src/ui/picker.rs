use super::{Key, Screen, Symbol, accent, clean, dimensions, key, paint, prompt};
use std::{
    env, fs, io,
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Mode {
    File,
    Item,
    Destination,
    Navigate,
    Folder,
    Create(&'static str),
}
impl Mode {
    fn folders_only(self) -> bool {
        matches!(
            self,
            Self::Destination | Self::Folder | Self::Navigate | Self::Create(_)
        )
    }
    fn label(self) -> &'static str {
        match self {
            Self::File => "Choose a file",
            Self::Item => "Choose an item",
            Self::Navigate => "Choose a directory",
            Self::Folder => "Choose a folder",
            Self::Destination => "Choose destination",
            Self::Create(_) => "Choose location",
        }
    }
}

struct Row {
    path: PathBuf,
    name: String,
    folder: bool,
    link: bool,
    hidden: bool,
}
fn entries(dir: &Path, mode: Mode) -> io::Result<Vec<Row>> {
    let mut rows = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let kind = entry.file_type()?;
        let folder = kind.is_dir() || kind.is_symlink() && path.is_dir();
        if !folder && (mode.folders_only() || mode == Mode::File && !path.is_file()) {
            continue;
        }
        let name = entry.file_name();
        rows.push(Row {
            path,
            name: clean(&name.to_string_lossy()),
            folder,
            link: kind.is_symlink(),
            hidden: name.as_bytes().starts_with(b"."),
        });
    }
    rows.sort_by_cached_key(|r| (!r.folder, r.name.to_lowercase()));
    Ok(rows)
}

pub(super) fn shorten(text: &str, width: usize) -> String {
    let n = text.chars().count();
    if n <= width {
        return text.to_owned();
    }
    let left = width / 3;
    let right = width.saturating_sub(left + 1);
    format!(
        "{}…{}",
        text.chars().take(left).collect::<String>(),
        text.chars().skip(n - right).collect::<String>()
    )
}

fn name_in(dir: &Path, label: &str) -> io::Result<Option<PathBuf>> {
    eprintln!("  {} {}", Symbol::Folder, clean(&dir.to_string_lossy()));
    loop {
        let name = prompt(&format!("{label} (blank cancels) ›"))?;
        if name.is_empty() {
            return Ok(None);
        }
        if Path::new(&name).file_name() == Some(name.as_ref()) {
            let path = dir.join(name);
            if !path.try_exists()? {
                return Ok(Some(path));
            }
            eprintln!(
                "{} Already exists. Choose a different name.",
                Symbol::Warning
            );
        } else {
            eprintln!(
                "{} Enter a single name without directory separators.",
                Symbol::Warning
            )
        }
    }
}

pub(super) fn pick(title: &str, mode: Mode) -> io::Result<Option<PathBuf>> {
    let mut dir = env::current_dir()?;
    let mut rows = entries(&dir, mode)?;
    let mut hidden = false;
    let mut index = 0usize;
    let mut query = String::new();
    let mut searching = false;
    let mut notice = String::new();
    let screen = Screen::enter()?;
    loop {
        let (height, width) = dimensions();
        let visible: Vec<_> = rows
            .iter()
            .filter(|r| {
                (hidden || !r.hidden)
                    && (query.is_empty() || r.name.to_lowercase().contains(&query))
            })
            .collect();
        // The first row in destination mode selects the open folder.
        let here = mode.folders_only() && query.is_empty();
        let offset = usize::from(here);
        let total = visible.len() + offset;
        index = index.min(total.saturating_sub(1));
        let count = height.saturating_sub(10).max(1).min(total);
        let start = index.saturating_sub(count / 2).min(total - count);
        let mut frame = format!(
            "\x1b[H\x1b[2J\n  {}  /  {}  /  {}\n  {}\n\n",
            accent("pplz"),
            title,
            mode.label(),
            paint(
                "2",
                &shorten(&clean(&dir.to_string_lossy()), width.saturating_sub(4))
            )
        );
        if total == 0 {
            frame.push_str("    No matching items\n")
        }
        for i in start..start + count {
            let (icon, label) = if here && i == 0 {
                let text = if mode == Mode::Navigate {
                    "Go here"
                } else if matches!(mode, Mode::Folder | Mode::Destination) {
                    "Use this folder"
                } else {
                    "Create here"
                };
                (Symbol::Folder, text.to_owned())
            } else {
                let r = &visible[i - offset];
                let name = shorten(&r.name, width.saturating_sub(9));
                (
                    Symbol::for_path(r.folder, r.link),
                    if r.folder { format!("{name}/") } else { name },
                )
            };
            frame += &icon.row(&label, i == index);
        }
        let status = if !notice.is_empty() {
            format!("{} {notice}", Symbol::Error)
        } else if searching || !query.is_empty() {
            format!("Filter  {query}{}", if searching { "▏" } else { "" })
        } else {
            format!(
                "{} items   /   hidden {}",
                visible.len(),
                if hidden { "shown" } else { "off" }
            )
        };
        let hint = match mode {
            Mode::Item => "Enter open/select   Space select folder",
            Mode::Navigate => "Enter open/go here",
            Mode::Folder => "Enter open/use",
            Mode::Destination => "Enter open/use   n new name here",
            Mode::Create(_) => "Enter open/create",
            Mode::File => "Enter open/read",
        };
        frame += &format!("\n  {status}\n  ↑ ↓ move   ← parent   → open   {hint}\n");
        frame += if searching {
            "  Type to filter   Enter finish   Esc clear"
        } else {
            "  / filter   . hidden   ~ home   Esc cancel"
        };
        eprint!("{frame}");
        notice.clear();
        let input = key()?;
        if searching {
            match input {
                Key::Escape => {
                    query.clear();
                    searching = false
                }
                Key::Enter => searching = false,
                Key::Byte(8 | 127) => {
                    query.pop();
                    index = 0;
                }
                Key::Byte(b @ 32..=126) => {
                    query.push((b as char).to_ascii_lowercase());
                    index = 0;
                }
                Key::Unicode(c) => {
                    query.extend(c.to_lowercase());
                    index = 0;
                }
                Key::Up | Key::Down => searching = false,
                _ => {}
            }
            if !matches!(input, Key::Up | Key::Down) {
                continue;
            }
        }
        let current = index.checked_sub(offset).and_then(|i| visible.get(i));
        let next = match input {
            Key::Escape | Key::Byte(b'q') => return Ok(None),
            Key::Up | Key::Byte(b'k') if total > 0 => {
                index = (index + total - 1) % total;
                continue;
            }
            Key::Down | Key::Byte(b'j') if total > 0 => {
                index = (index + 1) % total;
                continue;
            }
            Key::Byte(b'/') => {
                searching = true;
                continue;
            }
            Key::Byte(b'.') => {
                hidden = !hidden;
                index = 0;
                continue;
            }
            Key::Byte(b'~') => env::home_dir(),
            Key::Left | Key::Byte(8 | 127) => dir.parent().map(Path::to_owned),
            Key::Byte(b'n') if mode == Mode::Destination => {
                drop(screen);
                return name_in(&dir, "New name");
            }
            Key::Enter if here && index == 0 => {
                drop(screen);
                return match mode {
                    Mode::Create(kind) => name_in(&dir, &format!("New {kind} name")),
                    _ => Ok(Some(dir)),
                };
            }
            Key::Byte(b' ') if mode == Mode::Item => {
                if let Some(row) = current {
                    return Ok(Some(row.path.clone()));
                } else {
                    continue;
                }
            }
            Key::Enter | Key::Right => {
                let Some(row) = current else { continue };
                if row.folder {
                    Some(row.path.clone())
                } else if input == Key::Enter {
                    return Ok(Some(row.path.clone()));
                } else {
                    continue;
                }
            }
            _ => continue,
        };
        if let Some(next) = next {
            match entries(&next, mode) {
                Ok(new_rows) => {
                    let up = dir.parent() == Some(next.as_path());
                    rows = new_rows;
                    index = if up {
                        rows.iter()
                            .filter(|r| hidden || !r.hidden)
                            .position(|r| r.path == dir)
                            .map_or(0, |i| i + usize::from(mode.folders_only()))
                    } else {
                        0
                    };
                    dir = next;
                    query.clear();
                }
                Err(e) => notice = clean(&e.to_string()),
            }
        }
    }
}
