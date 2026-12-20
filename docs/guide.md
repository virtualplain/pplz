# Using pplz

[Install](../README.md#install) · [Build from source](../README.md#try-it-from-source) · [File browser](#browse-files-in-the-menu) · [Personal aliases](#personal-aliases) · [GNU aliases](#gnu-command-aliases) · [File safety](#file-safety-and-limitations)

## Shell integration

Follow the [setup instructions](../README.md#change-directory-and-complete-commands) in the shell you want to use. A child process can only change its own working directory. The shell function lets Rust resolve the destination and asks the current shell to change directory. Paths are passed as data, separate from the menu and command output.

| Command | Result |
| --- | --- |
| `pplz go` | Browse folders. Open one and select **Go here** |
| `pplz go to "my docs"` or `pplz cd "my docs"` | Change to a relative or absolute path |
| `pplz go home` or `pplz cd` | Return to your home directory |
| `pplz go up` or `pplz cd ..` | Go up one level |
| `pplz go up 3` | Go up three levels, stopping at the root |
| `pplz go back` or `pplz cd -` | Return to the previous directory in pplz |
| `pplz go forward` | Revisit the directory you just left |

Use `pplz go to home` for a folder named `home`. The path resolves to the physical directory, including through symbolic links. Use **Go back** and **Go forward** in the main menu to step through the same history. A successful navigation closes the menu so you can work in the new directory.

Each shell remembers its own successful directory changes through pplz. The history stays in memory and ends when the shell exits. Your shell’s ordinary `cd` does not add entries. Cancelling, selecting your current directory or failing to change directory leaves history intact. Visiting a new destination after going back clears the forward history.

If pplz asks for integration, run `type pplz` and check that it reports a function. Call `pplz` directly in the shell where you loaded the function. Running through Make, Cargo or a binary path bypasses it.

### Tab completion

Try Tab after `pplz `, `pplz go to `, `pplz make script.sh ` or `pplz help `. The app supplies command words and options. Your shell completes file and directory names.

If you only want completions, load one of these instead of `init`.

| Shell | Completions only |
| --- | --- |
| Zsh | `eval "$(pplz completions zsh)"` |
| Bash | `eval "$(pplz completions bash)"` |
| Fish | `pplz completions fish \| source` |

## Get help

Run `pplz help` to see every command. Press **?** in the main menu for the highlighted action, then press any key to return. Command pages show syntax, supported options, safety notes and examples.

```sh
pplz help copy
pplz cp --help
pplz create folder -h
pplz help set permissions
```

A standalone `-h` requests help, including in `pplz ls -h`. Use `pplz ls -lh` to list details with human-readable sizes. To pass a literal help flag, use a path like `./--help`, or use `--` with GNU path aliases and text output, as in `pplz cat -- --help` or `pplz say -- -h`.

## Read a listing

Both `pplz list` and `pplz ls` show the octal mode and three permission groups. For example, `0640  rw-   r--   ---` gives the owner read and write, the group read access, and everyone else no permissions through these bits. The `x` bit means execute a file or traverse a directory. These are Unix mode bits, not an effective access check for your account. Links show their own mode.

Below 72 columns the terminal hides size and modification time. Use `pplz ls -l` to show them anyway. When piped, `ls` prints names only and `ls -l` includes octal and symbolic modes without colour.

| Marker | Meaning | Terminal colour |
| --- | --- | --- |
| ❯ | Selection | Cyan |
| ▸ | Folder | Blue |
| · | File | Grey |
| ↗ | Symbolic link | Magenta |
| ✓ | Success | Green |
| ✗ | Error | Red |
| ! | Warning | Yellow |
| ? | Help | Bright magenta |

The exact shades follow your terminal theme. Set `NO_COLOR=1` to retain the markers without colour.

## Browse files in the menu

| Key | Action |
| --- | --- |
| ↑ / ↓ | Highlight an item |
| Enter / → | Open a folder. Enter also selects a file |
| ← / Backspace | Go to the parent folder |
| Space | Select a folder itself for copy, move, rename, Trash, permissions or timestamps |
| / | Filter the current listing as you type. Enter finishes filtering, Escape clears the filter |
| . / ~ | Toggle hidden entries or jump home |
| Escape | Cancel and return to the menu |

To copy or move, select the source, open the destination folder, and press Enter on **Use this folder**. Press **n** instead to give the item a new name there. To create a file or folder, select **Create here** and enter just its name. Spaces need no quotes in the menu. Only the explicit navigation actions change your shell’s current directory.

## Examples

Run these commands in an empty working folder with `pplz` on your path. The shell redirects output to `demo/notes.txt` and would replace any existing contents.

```sh
pplz whereami
pplz create folder demo/backup
pplz create file demo/notes.txt
pplz say "Hello world" > demo/notes.txt
pplz read demo/notes.txt with line numbers
pplz copy demo/notes.txt to demo/backup
pplz rename demo/backup/notes.txt to draft.txt
pplz move demo/backup/draft.txt to demo
pplz update timestamp demo/draft.txt
pplz make demo/draft.txt private
pplz set permissions 644 on demo/draft.txt
pplz list all in demo by date
pplz delete demo/draft.txt
```

- List accepts `all`, `everything` or `hidden`, followed by optional `files` or `folders`, `in PATH`, then `by name`, `by size` (largest first) or `by date` (newest first). Piped output contains one name per line. Folder sizes are not recursive.
- Read streams bytes. Use `pplz read a and b` to concatenate. Say prints its arguments separated by spaces.
- Create makes missing parent directories. Creating an existing file fails without truncation. Updating timestamps requires an existing readable path.
- Copy and move accept multiple sources before `to` when the target is an existing folder. The shell expands wildcards. Use `./*` to avoid treating filenames like `permanently` or `folder` as keywords. Rename takes just a new name in the same folder.
- Make accepts `executable` (add owner execute), `writable` (add owner write), `read-only` (remove all write bits), or `private` (keep only the owner's existing permissions). Set permissions takes three or four octal digits.
- Set `NO_COLOR=1` to disable colour or `PPLZ_PLAIN=1` for plain output with no menu. Without a terminal, invoking pplz with no arguments prints help. Feedback goes to stderr. Invalid syntax exits with 2 and operational errors with 1.

## Personal aliases

Open **Manage aliases** in the main menu. Select a saved alias to inspect its full command. Press Enter to keep it or type `y` and press Enter to remove it. Inspecting a shortcut never runs it.

- **Add a folder alias** asks for a name such as `code`. Browse to the directory and select **Use this folder**.
- **Add a program alias** asks for a name such as `open straddle` and a program such as `code`. Choose a folder or file, or add one argument at a time with **Add text or a flag**. Spaces need no quotes. Check the command preview, then choose **Save alias**. Escape cancels the draft from the argument menu.

`pplz alias NAME go FOLDER` saves the full path to an existing folder. You can use the shortcut from any directory after [enabling shell integration](#shell-integration). For example, `pplz alias code go ~/code` creates `pplz code`.

`pplz alias NAME run PROGRAM [ARGS...]` starts an executable with the arguments you saved. For example, `pplz alias open notes run code "$HOME/Project Notes"` creates `pplz open notes`. Your shell expands variables when you save the alias. Quote each argument containing spaces. Relative arguments resolve wherever you invoke the shortcut. Pipes, redirects and shell functions require a separate script.

Use one or more words starting with a lowercase English letter. Each word can also contain digits, hyphens and underscores. Reserve `go` and `run` for the action. The first word cannot be a built-in command or `remove`. Type the exact shortcut without extra arguments.

Run `pplz alias list` to inspect the saved commands. To change one, remove it with `pplz alias remove NAME` and save it again. Aliases are private to your user and persist across shells in `~/.config/pplz/aliases/` or `$XDG_CONFIG_HOME/pplz/aliases/`. Avoid saving passwords or tokens in arguments.

## GNU command aliases

These file and text aliases work after `pplz` and leave your shell configuration alone. They share the safety defaults of the English commands. They support a subset of GNU syntax.

| Short form | English form |
| --- | --- |
| `pplz ls -a demo` | `pplz list all in demo` |
| `pplz cat -n a b` | `pplz read a and b with line numbers` |
| `pplz cp a b` | `pplz copy a to b` |
| `pplz mv a b` | `pplz move a to b`, including renames |
| `pplz rm a` | `pplz delete a` (Trash) |
| `pplz mkdir -p a/b` | `pplz create folder a/b` |
| `pplz pwd` | `pplz whereami` |
| `pplz touch a` | `pplz create file a` if missing, otherwise `pplz update timestamp a` |
| `pplz echo hello` | `pplz say hello` |
| `pplz chmod 755 a` | `pplz set permissions 755 on a` |
| `pplz chmod +x a` | `pplz make a executable` (owner execute) |

Use `pplz help` for supported options. Put flags before paths. Use `--` to treat all following arguments as literal operands, e.g. `pplz ls -- files` or `pplz cp -- a to dest/` to copy both `a` and `to`. By default `cp` and `mv` also accept the English separator `to`. Use `pplz --overwrite cp a b` for intentional replacement. The `rm` alias always uses Trash, including for files named `permanently`. Only the English form supports permanent deletion.

## File safety and limitations

Copy and move refuse existing targets by default. Use `pplz --overwrite copy a to b` to replace a file. Directory trees are never merged. Copies preserve symlinks and ordinary permission bits. Extended attributes, ACLs and timestamps are not copied. Moves across filesystems fail. Multiple source operations can partially complete if a later item fails.

Delete moves items to macOS Trash or the Linux freedesktop home trash. If unavailable, including on unsupported mounts, it returns an error. **`pplz delete permanently PATH` removes files and whole directories recursively.** It asks for confirmation when stdin and stderr are terminals. Noninteractive use skips the prompt.

## Development

From the repository root, run `make` for a debug build or `make run` to open the menu. Use `make test` to run the tests. `make check` also runs rustfmt and Clippy. `make release` builds `target/release/pplz`.

### Source

- `src/navigation.rs` resolves destinations. The scripts in `shells/` apply directory changes and maintain session history.
- `src/shell.rs` generates shell setup and completion suggestions.
- `src/parser.rs` maps OS arguments to typed actions.
- `src/ui.rs` provides the interactive menu and feedback.
- `src/commands/` implements the actions with Rust's standard library.
- `src/platform.rs` and `src/linux_trash.rs` cover exclusive rename, Trash and local timestamps. The only crate dependency is `libc`. macOS also links the system CoreServices framework.
