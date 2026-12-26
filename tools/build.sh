#!/usr/bin/env bash
# Builds the static site into target/site. No server is needed to host the result.
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$HOME/.cargo/llvm-mingw/bin:$PATH"
# The worker has a profile of its own, so the two builds do not wait for each other.
cargo build --profile worker --target wasm32-unknown-unknown -p terraces-worker --target-dir target/front &
worker=$!
cargo leptos build --release --split
wait "$worker"
cp target/front/wasm32-unknown-unknown/worker/terraces_worker.wasm target/site/worker.wasm
bin=target/release/terraces
[ -f "$bin.exe" ] && bin="$bin.exe"
LEPTOS_OUTPUT_NAME=terraces LEPTOS_SITE_ROOT=target/site LEPTOS_SITE_PKG_DIR=pkg LEPTOS_ENV=PROD "$bin" --export
