use super::{accent, paint};
use std::fmt;

#[derive(Clone, Copy)]
pub enum Symbol {
    Selection,
    Folder,
    File,
    Link,
    Success,
    Error,
    Warning,
    Help,
}

impl Symbol {
    pub fn for_path(folder: bool, link: bool) -> Self {
        if link {
            Self::Link
        } else if folder {
            Self::Folder
        } else {
            Self::File
        }
    }

    // Keep the cursor separate from the type marker so navigating never
    // changes the colour used to identify a file, folder or link.
    pub fn row(self, label: &str, selected: bool) -> String {
        if selected {
            format!("  {} {self}  {}\n", Self::Selection, accent(label))
        } else {
            format!("    {self}  {label}\n")
        }
    }
}
impl fmt::Display for Symbol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (glyph, colour) = match self {
            Self::Selection => ("❯", "1;36"),
            Self::Folder => ("▸", "1;34"),
            Self::File => ("·", "90"),
            Self::Link => ("↗", "35"),
            Self::Success => ("✓", "1;32"),
            Self::Error => ("✗", "1;31"),
            Self::Warning => ("!", "1;33"),
            Self::Help => ("?", "95"),
        };
        f.write_str(&paint(colour, glyph))
    }
}
