#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."

export PROMPT_FILTER_HOME="$(mktemp -d)"
trap 'rm -rf "$PROMPT_FILTER_HOME"' EXIT

cargo fmt --all -- --check
cargo test --workspace
cargo build --workspace

./target/debug/prompt-filter --help >/dev/null
./target/debug/prompt-filter config path >/dev/null
./target/debug/prompt-filter template list >/dev/null
./target/debug/prompt-filter-wrapper harnesses >/dev/null

echo "prompt-filter smoke test passed"
