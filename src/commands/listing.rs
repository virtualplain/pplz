use super::*;
use crate::{
    parser::{Kind, Listing, Sort, Visibility},
    ui,
};

fn size(bytes: u64) -> String {
    let mut n = bytes as f64;
    for unit in ["B", "KB", "MB", "GB", "TB", "PB"] {
        if n < 1000.0 {
            return if unit == "B" {
                format!("{bytes} B")
            } else {
                format!("{n:.1} {unit}")
            };
        }
        n /= 1000.;
    }
    format!("{n:.1} EB")
}
// Each special bit shares its display position with the corresponding
// execute bit. Uppercase means the execute bit is absent.
fn permissions(mode: u32) -> String {
    let mut text = String::with_capacity(9);
    for (shift, special, letter) in [(6, 0o4000, 's'), (3, 0o2000, 's'), (0, 0o1000, 't')] {
        let bits = mode >> shift;
        text.push(if bits & 4 != 0 { 'r' } else { '-' });
        text.push(if bits & 2 != 0 { 'w' } else { '-' });
        text.push(match (mode & special != 0, bits & 1 != 0) {
            (true, true) => letter,
            (true, false) => letter.to_ascii_uppercase(),
            (false, true) => 'x',
            (false, false) => '-',
        });
    }
    text
}

pub(super) fn list(l: Listing, out: &mut io::StdoutLock<'_>) -> io::Result<()> {
    let mut rows = vec![];
    for item in fs::read_dir(&l.path).map_err(|e| context(&l.path, e))? {
        let item = item?;
        let name = item.file_name();
        let hidden = name.as_bytes().starts_with(b".");
        if matches!(l.visibility, Visibility::Hidden) && !hidden
            || matches!(l.visibility, Visibility::Normal) && hidden
        {
            continue;
        }
        let meta = item.metadata()?;
        if matches!(l.kind, Kind::Files) && !meta.is_file()
            || matches!(l.kind, Kind::Folders) && !meta.is_dir()
        {
            continue;
        }
        rows.push((name, meta));
    }
    rows.sort_by(|(a, x), (b, y)| {
        match l.sort {
            Sort::Name => std::cmp::Ordering::Equal,
            Sort::Size => y.len().cmp(&x.len()),
            Sort::Date => y.modified().ok().cmp(&x.modified().ok()),
        }
        .then(a.cmp(b))
    });
    let rich = out.is_terminal() && ui::rich();
    let width = if rich {
        ui::terminal_size(libc::STDOUT_FILENO).1
    } else {
        0
    };
    let compact = width < 72 && !l.long;
    let has_special = rows
        .iter()
        .any(|(_, m)| m.permissions().mode() & 0o7000 != 0);
    if rich {
        writeln!(
            out,
            "{}  {}  /  {} items",
            ui::Symbol::Folder,
            ui::accent(&ui::clean(&l.path.to_string_lossy())),
            rows.len()
        )?;
        if !rows.is_empty() {
            let header = if compact {
                "Mode  Owner Group Other     Name"
            } else {
                "Mode  Owner Group Other        Size   Modified              Name"
            };
            writeln!(out, "{}", ui::accent(header))?;
        }
    }
    for (name, meta) in &rows {
        if !rich && !l.long {
            out.write_all(name.as_bytes())?;
            writeln!(out)?;
            continue;
        }
        let mode = meta.permissions().mode() & 0o7777;
        let bits = permissions(mode);
        let name = ui::clean(&name.to_string_lossy());
        let label = if rich {
            let icon = ui::Symbol::for_path(meta.is_dir(), meta.is_symlink());
            format!("{icon}  {name}{}", if meta.is_dir() { "/" } else { "" })
        } else {
            name
        };
        if rich {
            write!(
                out,
                "{mode:04o}  {}   {}   {}    ",
                &bits[..3],
                &bits[3..6],
                &bits[6..]
            )?;
            if compact {
                writeln!(out, "{label}")?;
                continue;
            }
        } else {
            write!(out, "{mode:04o}  {bits}  ")?;
        }
        let bytes = if meta.is_dir() {
            "—".into()
        } else {
            size(meta.len())
        };
        let date = platform::timestamp(meta.modified()?)?.replace('T', " ");
        writeln!(out, "{bytes:>10}   {}   {label}", &date[..16])?;
    }
    if rich && !rows.is_empty() {
        let key = if width < 56 {
            "r read   w write   - absent\n   x run or enter a folder"
        } else {
            "r read   w write   x run or enter a folder   - absent"
        };
        writeln!(out, "\n{}  {key}", ui::Symbol::Help)?;
        if has_special {
            writeln!(
                out,
                "   s setuid/setgid   t sticky   uppercase means no execute"
            )?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::permissions;
    #[test]
    fn display_modes() {
        for (mode, bits) in [
            (0, "---------"),
            (0o644, "rw-r--r--"),
            (0o755, "rwxr-xr-x"),
            (0o4755, "rwsr-xr-x"),
            (0o2750, "rwxr-s---"),
            (0o1777, "rwxrwxrwt"),
            (0o7000, "--S--S--T"),
        ] {
            assert_eq!(permissions(mode), bits)
        }
    }
}
