#!/usr/bin/env bash
# Builds the static site into target/site. No server is needed to host the result.
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$HOME/.cargo/llvm-mingw/bin:$PATH"
# The newest wasm-opt. Without this line cargo-leptos takes 123.
export LEPTOS_WASM_OPT_VERSION="${LEPTOS_WASM_OPT_VERSION:-version_134.a}"
cargo leptos build --release --split
bin=target/release/atlas
[ -f "$bin.exe" ] && bin="$bin.exe"
LEPTOS_OUTPUT_NAME=atlas LEPTOS_SITE_ROOT=target/site LEPTOS_SITE_PKG_DIR=pkg LEPTOS_ENV=PROD "$bin" --export
