# ![pplz](docs/assets/pplz-banner.svg)

**Pick a file in the terminal. See the command you can type next time.**

By [Virtual Plain](https://github.com/virtualplain) · macOS and Linux

[![Latest release](https://img.shields.io/github/v/release/virtualplain/pplz?label=release&color=FFE084&labelColor=384550)](https://github.com/virtualplain/pplz/releases/latest) [![CI](https://github.com/virtualplain/pplz/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/virtualplain/pplz/actions/workflows/ci.yml)

Run `pplz` to browse files with the arrow keys, or type a command like `pplz copy notes.txt to docs/`. The menu shows the equivalent command for each action. Both use the same local file operations.

![Copy packing.txt into trips in the menu, list files, go to trips, list its contents, read packing.txt with line numbers and go back.](docs/assets/demo.gif)

## Install

On a Mac with Apple silicon or on x86-64 Linux, use [Homebrew](https://brew.sh/).

```sh
brew install virtualplain/tap/pplz
pplz --version
pplz list
```

Run `pplz` to open the menu. [Enable shell integration](#change-directory-and-complete-commands) for `pplz go`, `pplz go back` and Tab completion. To update, run `brew upgrade pplz`.

## Try it from source

You’ll need a recent stable Rust toolchain with Cargo. From the repository root, build the binary and put it on your current shell’s path.

```sh
cargo build --release --locked
export PATH="$PWD/target/release:$PATH"
pplz list folders in src
```

In Fish, use `set -gx PATH "$PWD/target/release" $PATH` in place of the export line.

You should see three folders named `commands`, `parser` and `ui`. The listing groups permissions by owner, group and everyone else.

## Change directory and complete commands

On macOS with Zsh, add the following line to `~/.zshrc` after your Homebrew setup and any existing `compinit` call. Run it in your terminal too, or open a new terminal window.

```zsh
eval "$(pplz init zsh)"
```

For Bash or Fish, use the matching line below. This enables `go`, its `cd` alias and Tab completion across the app. It defines a function named `pplz` and leaves your existing `go` and `cd` commands alone.

| Shell | Run in your terminal | Startup file |
| --- | --- | --- |
| Bash | `eval "$(pplz init bash)"` | `~/.bashrc` |
| Fish | `pplz init fish \| source` | `~/.config/fish/config.fish` |

To keep it enabled, add the line to your startup file after Homebrew or your source build is on your `PATH`.

Try this from the repository root.

```sh
pplz go to src
pplz cd commands
pplz go back
pplz go forward
pplz go up 2
```

You’ll finish back at the repository root. History belongs to this shell session. Run `pplz go` to pick a folder, or choose **Go to a folder** in the main menu. Press Tab after `pplz list files by ` to see the sort options.

See the [shell guide](docs/guide.md#shell-integration) for history, troubleshooting and completions without navigation.

## Save your own aliases

Run `pplz` and choose **Manage aliases** to browse, add or remove shortcuts. Choose **Add a folder alias** to pick a directory, or **Add a program alias** to build a command using files, folders and text.

Give a folder a short name, or save a command you run often. For example, if you keep projects in `~/code` and use the VS Code `code` command, try these shortcuts.

```sh
pplz alias code go ~/code
pplz alias open straddle run code ~/code/virtualplain/straddle
```

Now `pplz code` takes you to your code folder and `pplz open straddle` opens the project in VS Code. Folder shortcuts use [shell integration](#change-directory-and-complete-commands) and work with `pplz go back`. After upgrading, reload your shell integration once. New aliases appear in Tab completion immediately.

Run `pplz alias list` to see your shortcuts or `pplz alias remove open straddle` to remove one. See [personal aliases](docs/guide.md#personal-aliases) for naming and storage.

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
