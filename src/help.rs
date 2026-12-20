use crate::ui;
use std::{
    ffi::OsString,
    io::{self, IsTerminal, Write},
};

struct Topic {
    names: &'static [&'static str],
    summary: &'static str,
    usage: &'static str,
    notes: &'static str,
    examples: &'static str,
}

const TOPICS: &[Topic] = &[
    Topic {
        names: &["go", "cd"],
        summary: "Change your shell’s directory",
        usage: "go [to PATH | home | up [N] | back | forward]\ncd [PATH | -]",
        notes: "Enable shell integration first with 'pplz help init'.\nRun go to pick a folder. cd without arguments goes home.\nBack and forward use this shell’s pplz history. cd - goes back.\nUse 'go to home' for a folder literally named home.",
        examples: "go to docs\ngo up 2\ngo back\ngo forward\ncd src",
    },
    Topic {
        names: &["alias"],
        summary: "Save a folder or program shortcut",
        usage: "alias NAME go FOLDER\nalias NAME run PROGRAM [ARGS...]\nalias list\nalias remove NAME",
        notes: "Choose Manage aliases in the main menu to browse, add or remove shortcuts.\nUse one or more lowercase words. Built-in commands are reserved.\nFolder shortcuts need shell integration and share your go history.\nRun starts a program directly with the saved arguments. Quote paths with spaces.",
        examples: "alias code go ~/code\ncode\nalias open straddle run code ~/code/virtualplain/straddle\nopen straddle\nalias list\nalias remove open straddle",
    },
    Topic {
        names: &["init"],
        summary: "Enable navigation and completions",
        usage: "init zsh|bash|fish",
        notes: "Load the matching line in your shell, or add it to your startup file.\nZsh (after compinit)   eval \"$(pplz init zsh)\"\nBash                   eval \"$(pplz init bash)\"\nFish                   pplz init fish | source\nKeep the binary on PATH. Only the pplz command is wrapped.",
        examples: "init zsh\ninit bash\ninit fish",
    },
    Topic {
        names: &["completions"],
        summary: "Print Tab completion scripts",
        usage: "completions zsh|bash|fish",
        notes: "Use init for navigation and completions together. For completions alone, run\neval \"$(pplz completions bash)\", eval \"$(pplz completions zsh)\" after compinit,\nor pplz completions fish | source.",
        examples: "completions zsh\ncompletions bash\ncompletions fish",
    },
    Topic {
        names: &["list", "ls"],
        summary: "Browse a directory",
        usage: "list [all|everything|hidden] [files|folders] [in PATH] [by name|size|date]\nls [-laAhSt] [DIRECTORY]",
        notes: "By default, show visible items in the current directory, sorted by name.\nUse all or everything to include hidden items, or hidden to show only those.\n-a, -A  Include hidden entries     -S  Largest first\n-l      Show details when piped    -t  Most recently modified first\nMode is octal. Owner, Group and Other show r (read), w (write), and x\n(run a file or enter a folder). A dash means the bit is off.\nUse -lh for full details even on narrow terminals or -h for help.",
        examples: "list files in downloads by size\nlist hidden folders\nls -lah .",
    },
    Topic {
        names: &["read", "cat"],
        summary: "Print file contents in order",
        usage: "read FILE [and FILE ...] [with line numbers]\ncat [-n] FILE...",
        notes: "Use 'with line numbers' or -n to number lines across files.\nWithout numbering, file bytes are copied directly to standard output.",
        examples: "read \"meeting notes.txt\"\nread first.txt and second.txt with line numbers\ncat -n README.md",
    },
    Topic {
        names: &["copy", "cp"],
        summary: "Copy files or folders",
        usage: "[--overwrite] copy [folder] SOURCE... to DEST\n[--overwrite] cp [-rR] SOURCE... DEST",
        notes: "Folders are copied recursively by default (-r and -R are accepted).\nFor multiple sources, DEST must be an existing directory.\nUse --overwrite before the command to replace files. Folders are never merged.",
        examples: "copy notes.txt to backup.txt\ncp -r src backup\n--overwrite cp a.txt b.txt",
    },
    Topic {
        names: &["move", "mv"],
        summary: "Move or rename files and folders",
        usage: "[--overwrite] move [folder] SOURCE... to DEST\n[--overwrite] mv SOURCE... DEST",
        notes: "An existing destination folder receives the source under its original name.\nFor multiple sources, specify an existing folder. Moves stay on one filesystem.\nUse --overwrite before the command to replace files. See also 'pplz help rename'.",
        examples: "move notes.txt to docs/\nmv old.txt new.txt\nmv a.txt b.txt docs/",
    },
    Topic {
        names: &["rename"],
        summary: "Change a name in its current folder",
        usage: "[--overwrite] rename PATH to NEW_NAME",
        notes: "Supply a name without directory separators. Use move or mv to change folders.\nAn existing file is protected unless you put --overwrite before rename.",
        examples: "rename docs/draft.txt to final.txt\nrename \"Old project\" to project",
    },
    Topic {
        names: &["delete", "rm"],
        summary: "Move files or folders to Trash",
        usage: "delete [permanently] [folder] PATH...\nrm [-rR] PATH...",
        notes: "rm always uses Trash, including for directories (-r and -R are accepted).\nIf Trash is unavailable, the operation fails. Use ./folder for a literal name.\nWarning: delete permanently removes entire trees without Trash.\nIt asks for confirmation only when both stdin and stderr are terminals.",
        examples: "delete draft.txt\ndelete folder old-project\nrm a.txt b.txt",
    },
    Topic {
        names: &["create"],
        summary: "Create a new file or folder",
        usage: "create file PATH\ncreate folder PATH",
        notes: "Missing parents are created automatically. Existing files are never truncated.\nSee also 'pplz help touch' and 'pplz help mkdir'.",
        examples: "create file docs/notes.txt\ncreate folder projects/src",
    },
    Topic {
        names: &["create folder", "mkdir"],
        summary: "Create folders and missing parents",
        usage: "create folder PATH\nmkdir [-p] DIRECTORY...",
        notes: "Parent directories are created automatically. The -p flag is optional.\nAn existing folder is left unchanged.",
        examples: "create folder projects/src\nmkdir -p docs/api docs/guides",
    },
    Topic {
        names: &["create file", "touch"],
        summary: "Create files or update timestamps",
        usage: "create file PATH\ntouch PATH...",
        notes: "create file creates parent folders and fails if the file already exists.\ntouch needs an existing parent. It creates a missing file or updates access\nand modification times without changing the contents.",
        examples: "create file docs/README.md\ntouch a.txt b.txt",
    },
    Topic {
        names: &["update timestamp"],
        summary: "Refresh timestamps on an existing path",
        usage: "update timestamp PATH",
        notes: "Set access and modification times to now. The path must exist and be readable.\nUse touch if you also want to create missing files.",
        examples: "update timestamp notes.txt\ntouch notes.txt",
    },
    Topic {
        names: &["whereami", "pwd"],
        summary: "Show the current directory",
        usage: "whereami\npwd",
        notes: "Print the absolute path of the working directory. Takes no arguments.",
        examples: "whereami\npwd",
    },
    Topic {
        names: &["say", "echo"],
        summary: "Print text",
        usage: "say [WORD ...]\necho [WORD ...]",
        notes: "Arguments are separated by spaces and followed by a newline.\nUse -- before literal text such as --help.",
        examples: "say \"Hello world\"\necho -- --help",
    },
    Topic {
        names: &["make"],
        summary: "Adjust permissions by name",
        usage: "make PATH executable|read-only|writable|private",
        notes: "executable   Add owner execute permission\nwritable     Add owner write permission\nread-only    Remove all write permissions\nprivate      Keep only existing owner permissions\nUse 'pplz help chmod' for numeric modes. Specify the target of a symbolic link.",
        examples: "make script.sh executable\nmake notes.txt private",
    },
    Topic {
        names: &["set permissions", "chmod"],
        summary: "Set file or folder permissions",
        usage: "set permissions MODE on PATH\nchmod MODE PATH...",
        notes: "Use three or four octal digits. chmod also accepts +x or u+x (owner execute),\nu+w (owner write), and a-w (remove all write permissions).\nSymbolic links are rejected. See 'pplz help make' for named permissions.",
        examples: "set permissions 644 on notes.txt\nchmod +x script.sh\nchmod 755 bin tools",
    },
    Topic {
        names: &["help"],
        summary: "Find commands and examples",
        usage: "help [COMMAND]\nCOMMAND --help\nCOMMAND -h",
        notes: "Use an English command, a phrase or a GNU alias. In the menu press ? for help.\nUse -- before literal operands for GNU path aliases, or prefix paths with ./.",
        examples: "help create folder\ncp --help\nlist -h",
    },
];

pub fn commands() -> impl Iterator<Item = &'static str> {
    TOPICS
        .iter()
        .flat_map(|t| t.names.iter())
        .map(|n| n.split_ascii_whitespace().next().unwrap())
        .filter({
            let mut seen = std::collections::HashSet::new();
            move |word| seen.insert(*word)
        })
}

fn lookup(name: &str) -> Option<&'static Topic> {
    TOPICS.iter().find(|t| t.names.contains(&name))
}

fn heading(text: &str, styled: bool) -> String {
    if styled {
        ui::accent(text)
    } else {
        text.to_owned()
    }
}
pub fn page(name: &str) -> Option<String> {
    let t = lookup(name)?;
    let styled = io::stdout().is_terminal() && ui::rich();
    let commands = |text: &str| {
        text.lines()
            .map(|line| format!("  pplz {line}"))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let title = heading(&format!("pplz {name}"), styled);
    let title = if styled {
        format!("{} {title}", ui::Symbol::Help)
    } else {
        title
    };
    let notes = if styled && t.notes.contains("Warning:") {
        t.notes
            .replace("Warning:", &format!("{} Warning:", ui::Symbol::Warning))
    } else {
        t.notes.to_owned()
    };
    Some(format!(
        "{}  /  {}\n\n{}\n{}\n\n{}\n\n{}\n{}",
        title,
        t.summary,
        heading("Usage", styled),
        commands(t.usage),
        notes,
        heading("Examples", styled),
        commands(t.examples)
    ))
}

pub fn print(name: &str) -> io::Result<()> {
    let mut out = io::stdout().lock();
    if name.is_empty() {
        let styled = out.is_terminal() && ui::rich();
        writeln!(
            out,
            "{} — ask your terminal nicely\n",
            heading("pplz", styled)
        )?;
        writeln!(
            out,
            "  pplz                     Open the interactive menu\n  pplz help COMMAND        Show usage and examples\n  pplz COMMAND --help      Show the same help (also -h)\n  pplz --version           Print the version\n"
        )?;
        if styled {
            write!(out, "{} ", ui::Symbol::Help)?;
        }
        writeln!(out, "{}", heading("Commands", styled))?;
        for t in TOPICS {
            writeln!(out, "  {:<29} {}", t.names.join(", "), t.summary)?;
        }
        writeln!(
            out,
            "\nTry 'pplz list', 'pplz help create folder' or 'pplz cp --help'.\nUse --overwrite before copy, move or rename to replace files.\nDelete uses Trash by default. GNU aliases support common options only."
        )
    } else {
        writeln!(out, "{}", page(name).expect("validated topic"))
    }
}

fn topic(args: &[OsString]) -> &str {
    args.first().and_then(|s| s.to_str()).unwrap_or("")
}

pub fn command(args: &[OsString]) -> &str {
    let args = if topic(args) == "--overwrite" {
        &args[1..]
    } else {
        args
    };
    match (topic(args), args.get(1).and_then(|s| s.to_str())) {
        ("create", Some("file")) => "create file",
        ("create", Some("folder")) => "create folder",
        ("update", _) => "update timestamp",
        ("set", _) => "set permissions",
        (verb, _) if lookup(verb).is_some() => verb,
        _ => "",
    }
}

// Resolve help before parsing any mutating command. Stop at the literal separator.
pub fn request(args: &[OsString]) -> Option<Result<&str, &'static str>> {
    if args.is_empty() {
        return Some(Ok(""));
    }
    let explicit = matches!(topic(args), "help" | "--help" | "-h");
    let words = if explicit { &args[1..] } else { args };
    let end = words.iter().position(|s| s == "--").unwrap_or(words.len());
    let flag = words[..end].iter().position(|s| s == "--help" || s == "-h");
    if !explicit && flag.is_none() {
        return None;
    }
    let words = &words[..flag.unwrap_or(end)];
    if words.is_empty() {
        return Some(Ok(""));
    }
    let name = command(words);
    if name.is_empty() || (explicit && words.len() > 1 && !words.iter().eq(name.split_whitespace()))
    {
        return Some(Err("Unknown help topic."));
    }
    Some(Ok(name))
}
