# ![pplz](docs/assets/pplz-banner.svg)

**Pick a file in the terminal. See the command you can type next time.**

By [Virtual Plain](https://github.com/virtualplain) · In development · macOS and Linux

Run `pplz` to browse files with the arrow keys, or type a command like `pplz copy notes.txt to docs/`. The menu shows the equivalent command for each action. Both use the same local file operations.

## Try it from source

You’ll need a recent stable Rust toolchain with Cargo. From the repository root, build the binary and put it on your current shell’s path.

```sh
cargo build --release --locked
export PATH="$PWD/target/release:$PATH"
pplz list folders in src
```

You should see three folders named `commands`, `parser` and `ui`. The listing groups permissions by owner, group and everyone else.

## Find a file without typing its path

Run `pplz` from the repository root.

1. Choose **Read a file** and press **Enter**.
2. Press **/**, type `readme` and press **Enter** to finish filtering.
3. Press **Enter** on `README.md` to read this page in your terminal.

You’ll see the command with the full path. Next time, from the same folder, you can type `pplz read README.md`.

## Commands you can read aloud

| Task | Command | Short form |
| --- | --- | --- |
| Include hidden files | `pplz list all` | `pplz ls -a` |
| Number the lines | `pplz read notes.txt with line numbers` | `pplz cat -n notes.txt` |
| Copy a file | `pplz copy notes.txt to docs/` | `pplz cp notes.txt docs/` |
| Rename a file | `pplz rename draft.txt to final.txt` | `pplz mv draft.txt final.txt` |
| Make a script executable for its owner | `pplz make build.sh executable` | `pplz chmod +x build.sh` |

The short forms work inside `pplz` and support a subset of GNU options. Your existing shell commands stay as they are.

## What happens to your files

- **Copy, move and rename** stop if they would replace a file. Put `--overwrite` before the command to allow replacement.
- **Delete and rm** send items to Trash. If Trash is unavailable, the operation fails.
- **`pplz delete permanently`** bypasses Trash and can remove whole folders. It skips confirmation when standard input or standard error is redirected.

## Help

Press **?** on a menu action, run `pplz help` or try `pplz help copy`. The [command guide](docs/guide.md) covers keyboard shortcuts, permissions, aliases and filesystem limits.

To report a problem, open an issue in this repository with your operating system, the output of `pplz --version` and the steps to reproduce it. Remove private paths, credentials and file contents before sharing.
