# Aftermath

**What did that command leave behind?**

Put `aftermath` before a command and get a terminal receipt showing which paths grew or shrank, how long the command ran, and how much memory it peaked at. Your command keeps the terminal until it finishes. Then the crab sails in.

![Aftermath's terminal demo showing a Rust build, paths sorted by disk change and an orange crab on a cargo ship](docs/terminal.gif)

*The built-in demo uses sample data. Try it without scanning a single file.*

## Quick start

From a checkout on Linux with stable Rust installed, run

```sh
cargo run --locked -- --demo
```

Press **f** twice to see only the paths that shrank. Press **q** to return to your shell. For a real comparison, run `./demo.sh` to build Aftermath twice in a temporary directory. Dismiss each receipt to continue.

Install the binary from this checkout with `cargo install --locked --path .`. Then try it in a project directory.

```sh
aftermath -d 3 cargo build
aftermath --exclude .git --exclude logs npm install
aftermath --plain sh -c 'make clean && make'
```

## Reading a receipt

A build can add 100 MiB of new objects and remove 90 MiB of old ones. The total says **+10 MiB**. The path table shows where the space went. Increase `--depth` to see changes that would otherwise cancel out inside a folder.

| Key | Action |
| --- | --- |
| ↑ ↓ or j k | Select a path |
| Page Up / Page Down | Move one page |
| Home / End or g / G | Jump to the first or last path |
| f | Cycle through all paths, growth and shrinkage |
| s | Sort by absolute change or path |
| b | Toggle exact bytes for disk changes and peak memory |
| Space | Pause or resume the ship |
| ? | Toggle keyboard help |
| q, Esc or Enter | Return to your shell |

The view resizes with the terminal. A compact receipt remains in scrollback. Set `NO_COLOR=1` to turn off color.

## Choose what to measure

```text
aftermath [OPTIONS] [--] PROGRAM [ARG ...]
```

| Option | Effect |
| --- | --- |
| `-d N`, `--depth N` | Group by the first N path components. Defaults to 1. |
| `--root DIR` | Scan an existing directory. The command still runs in your current directory. |
| `--exclude PATH` | Skip a file or directory relative to the measured root. Repeat for more paths. No glob expansion. |
| `--plain` | Skip the interactive view. Show up to eight largest changes. |
| `--json` | Write one [JSON receipt](docs/receipts.md#json) on the final line of stderr. |
| `--demo` | Explore a built-in sample. Works with `--plain` or `--json`. |
| `-h`, `--help` or `-V`, `--version` | Display usage or the installed version. |

Options after the program name go to the program. With redirected streams, an unavailable terminal or a window smaller than 28 × 11, Aftermath falls back to text. The command's stdout stays separate from the receipt, and the command's exit code is preserved.

## What counts

Aftermath compares two local directory snapshots. It measures **allocated blocks of regular files** under the selected root. The scanner reads metadata, skips symlinks and counts hard-linked data once. Concurrent writes from other programs count too. Files created and removed between scans, caches outside the root and content edits that keep the same allocation won't appear as disk growth.

Start in a project folder. Both scans take time and memory proportional to the paths visited. Aftermath has no daemon, account, telemetry or saved history. The supplied command runs with your normal access.

[Measurement details](docs/receipts.md) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md) · [Changelog](CHANGELOG.md) · [GPL-3.0-only](LICENSE)
