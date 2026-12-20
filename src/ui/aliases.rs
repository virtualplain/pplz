use super::{
    Key, Mode, Screen, Symbol, accent, clean, command_line, dimensions, key, picker, prompt,
    warning,
};
use crate::shortcuts;
use std::{ffi::OsString, io};

fn choose(title: &str, rows: &[(Symbol, String)], index: &mut usize) -> io::Result<Option<usize>> {
    let _screen = Screen::enter()?;
    *index = (*index).min(rows.len() - 1);
    loop {
        let (height, width) = dimensions();
        let count = height.saturating_sub(7).clamp(1, rows.len());
        let start = index.saturating_sub(count / 2).min(rows.len() - count);
        let mut frame = format!(
            "\x1b[H\x1b[2J\n  {}  /  {}\n\n",
            accent("pplz"),
            picker::shorten(title, width.saturating_sub(12))
        );
        for (i, (icon, label)) in rows.iter().enumerate().skip(start).take(count) {
            frame += &icon.row(
                &picker::shorten(label, width.saturating_sub(9)),
                i == *index,
            );
        }
        eprint!("{frame}\n  ↑ ↓  choose    Enter  select    Esc  back");
        match key()? {
            Key::Escape | Key::Byte(b'q') => return Ok(None),
            Key::Enter => return Ok(Some(*index)),
            Key::Up | Key::Byte(b'k') => *index = (*index + rows.len() - 1) % rows.len(),
            Key::Down | Key::Byte(b'j') => *index = (*index + 1) % rows.len(),
            _ => {}
        }
    }
}

fn program(args: &mut Vec<OsString>) -> io::Result<bool> {
    let executable = prompt("Program, e.g. code (blank cancels) ›")?;
    if executable.trim().is_empty() {
        return Ok(false);
    }
    args.push("run".into());
    args.push(executable.into());
    let first_arg = args.len();
    loop {
        let mut rows = vec![
            (Symbol::Success, "Save alias".into()),
            (Symbol::Folder, "Choose a folder".into()),
            (Symbol::File, "Choose a file".into()),
            (Symbol::File, "Add text or a flag".into()),
        ];
        if args.len() > first_arg {
            rows.push((Symbol::Warning, "Undo last argument".into()));
        }
        let title = clean(&format!("pplz alias {}", command_line(args)));
        match choose(&title, &rows, &mut 0)? {
            None => return Ok(false),
            Some(0) => return Ok(true),
            Some(i @ (1 | 2)) => {
                let mode = if i == 1 { Mode::Folder } else { Mode::File };
                if let Some(path) = picker::pick("Program argument", mode)? {
                    args.push(path.into_os_string());
                }
            }
            Some(3) => {
                let text = prompt("One argument, no quotes needed (blank skips) ›")?;
                if !text.is_empty() {
                    args.push(text.into())
                }
            }
            Some(_) => {
                args.pop();
            }
        }
    }
}

fn add(folder: bool) -> io::Result<()> {
    let example = if folder { "code" } else { "open straddle" };
    let name = prompt(&format!("Alias name, e.g. {example} (blank cancels) ›"))?;
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.is_empty() {
        return Ok(());
    }
    if !shortcuts::valid(&name) {
        return Err(io::Error::other(
            "Use lowercase words and avoid built-in commands. See 'pplz help alias'.",
        ));
    }
    let mut args: Vec<OsString> = name.split(' ').map(Into::into).collect();
    if folder {
        let Some(path) = picker::pick("Folder alias", Mode::Folder)? else {
            return Ok(());
        };
        args.push("go".into());
        args.push(path.into_os_string());
    } else if !program(&mut args)? {
        return Ok(());
    }
    eprintln!(
        "{}",
        accent(&clean(&format!("$ pplz alias {}", command_line(&args))))
    );
    shortcuts::manage(&args)?;
    eprintln!(
        "{} Try {}",
        Symbol::Success,
        accent(&format!("pplz {name}"))
    );
    prompt("Enter for aliases ›")?;
    Ok(())
}

fn inspect(name: &str) -> io::Result<()> {
    eprintln!("\n  {}", accent(&format!("pplz {name}")));
    match shortcuts::load(name) {
        Ok(target) => eprintln!("  $ pplz alias {name} {}", clean(&command_line(&target))),
        Err(e) => super::error(e),
    }
    if warning("Remove this alias? [y/N]")?.eq_ignore_ascii_case("y") {
        eprintln!("{}", accent(&format!("$ pplz alias remove {name}")));
        shortcuts::manage(&["remove".into(), name.into()])?;
        prompt("Enter for aliases ›")?;
    }
    Ok(())
}

pub(super) fn manage() -> io::Result<()> {
    let mut index = 0;
    loop {
        let mut rows = vec![
            (Symbol::Folder, "Add a folder alias".into()),
            (Symbol::Link, "Add a program alias".into()),
        ];
        let names: Vec<_> = shortcuts::names()?.into_iter().collect();
        for name in &names {
            let (icon, description) = match shortcuts::load(name) {
                Ok(target) => {
                    let icon = if target[0] == "go" {
                        Symbol::Folder
                    } else {
                        Symbol::Link
                    };
                    (icon, clean(&command_line(&target[1..])))
                }
                Err(_) => (Symbol::Warning, "Unreadable alias".into()),
            };
            rows.push((icon, format!("pplz {name} → {description}")));
        }
        let title = format!("Manage aliases  /  {} saved", names.len());
        let Some(i) = choose(&title, &rows, &mut index)? else {
            return Ok(());
        };
        let result = if i < 2 {
            add(i == 0)
        } else {
            inspect(&names[i - 2])
        };
        if let Err(e) = result {
            super::error(e);
            prompt("Enter for aliases ›")?;
        }
    }
}
