# Contributing to Aftermath

Use stable Rust on Linux. For a bug fix, start with a small reproducer in a temporary directory. For a new feature, describe the command and receipt you want in an issue so others can weigh in before you start.

## Before opening a pull request

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked
python3 tests/terminal.py
```

Keep each pull request focused on a single change. Include a regression test where practical. For terminal changes, try a narrow window, resize while the receipt is open and verify the shell works after quitting. For output changes, check exit codes and redirected streams with both `--plain` and `--json`.

Use synthetic data in examples and screenshots. Follow [the private reporting guide](SECURITY.md) for security issues.
