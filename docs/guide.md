# Using pplz

[Build and try pplz](../README.md#try-it-from-source) · [File browser](#browse-files-in-the-menu) · [Aliases](#gnu-command-aliases) · [File safety](#file-safety-and-limitations)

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

To copy or move, select the source, open the destination folder, and press Enter on **Use this folder**. Press **n** instead to give the item a new name there. To create a file or folder, select **Create here** and enter just its name. Spaces need no quotes in the menu. Browsing never changes your shell's current directory.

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

## GNU command aliases

These ten aliases work after `pplz` and leave your shell configuration alone. They share the safety defaults of the English commands. They support a subset of GNU syntax.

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

- `src/parser.rs` maps OS arguments to typed actions.
- `src/ui.rs` provides the interactive menu and feedback.
- `src/commands/` implements the actions with Rust's standard library.
- `src/platform.rs` and `src/linux_trash.rs` cover exclusive rename, Trash and local timestamps. The only crate dependency is `libc`. macOS also links the system CoreServices framework.
