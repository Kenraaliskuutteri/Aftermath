#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
cargo build --quiet --locked --release
bin="$PWD/target/release/aftermath"
demo=$(mktemp -d)
trap 'rm -rf -- "$demo"' EXIT
cp -r Cargo.toml Cargo.lock src "$demo/"
cd "$demo"
export CARGO_TARGET_DIR="$demo/target"
for run in "Fresh build" "Repeat build"; do
    printf '\n%s\n' "$run"
    "$bin" --depth 3 cargo build --locked --quiet
done
