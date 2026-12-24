# Measurement details

## Time and memory

Wall time starts just before spawning the program and ends when Linux reports its exit. Scanning, comparing snapshots and reading the TUI are outside that interval. Peak RSS is Linux `wait4`'s largest reported resident set for one process in the waited tree. Several parallel workers can use more memory together. A zero reading appears as unavailable. User and system CPU time can exceed wall time when work runs in parallel.

## Disk

One snapshot precedes the command and one follows it. Aftermath uses the difference in `st_blocks × 512` for each relative file path. On a typical filesystem a one-byte file can consume 4 KiB, and a sparse file with a large logical length can consume almost nothing. Directory metadata, symlinks encountered inside the root and special files are excluded. Hidden files and mounted directories under the root are included unless excluded.

- `--depth 1` groups `target/debug/app` under `target`. With `-d 2` the same file counts toward `target/debug`. This changes grouping, not scan depth.
- Created and removed counts are names. A rename counts as one of each. Moving across groups can produce opposite bars with zero net change.
- A hard link adds a name. Storage is counted once per device and inode in each snapshot. A surviving name is preferred when attributing shared blocks. Shared extents, open deleted files and links outside the root can cause differences from free-space tools.
- An incomplete scan leaves disk data unavailable. The command still runs if its measurement directory exists but contains unreadable paths. A missing or invalid root at startup stops execution before launch.
- No attempt is made to identify which process wrote each file. Use a quiet directory or `--exclude` to limit background changes.

## JSON

To keep a build's stdout separate and extract just the receipt, write stderr outside the measured directory. This example uses a temporary log and requires jq.

```sh
log=$(mktemp)
aftermath --json -d 3 cargo build 2>"$log"
status=$?
tail -n 1 "$log" | jq .
printf 'Exit code %s\\n' "$status"
rm -f "$log"
```

The receipt begins on a fresh line, even after a command that omitted its final newline. Setup or launch errors produce a diagnostic instead of a receipt. A program that leaves background processes writing to the same stderr can append output after the receipt.

| Field | Meaning |
| --- | --- |
| `schema_version` | Integer 1 |
| `demo` | True for synthetic data |
| `program` | Display name of the executable, without arguments |
| `exit_code` | Program exit code, or 128 plus its terminating signal |
| `elapsed_ms` | Wall time in whole milliseconds |
| `cpu_user_us`, `cpu_system_us` | User and system CPU time in microseconds |
| `peak_rss_bytes` | Maximum reported resident set in bytes or null |
| `scan_ms`, `scan_errors` | Combined snapshot and comparison milliseconds, and count of scan failures |
| `disk` | Object below or null if a scan was incomplete |
| `disk.net_bytes` | Signed sum of group deltas |
| `disk.created`, `disk.removed` | Number of paths added and removed |
| `disk.changes` | Array of relative `path` and signed `bytes` pairs in descending absolute size order. Zero deltas are omitted. |

Non-UTF-8 names use replacement characters for display and JSON. Review paths before sharing reports. Run `aftermath --demo --json` for a complete example.
