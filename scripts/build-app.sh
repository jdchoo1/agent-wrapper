#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT/app"

pnpm install --frozen-lockfile
pnpm tauri build

echo "app bundle: $ROOT/app/src-tauri/target/release/bundle"
