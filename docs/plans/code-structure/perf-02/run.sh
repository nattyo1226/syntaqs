#!/bin/sh
# Run from the workspace root. Build only in a disposable directory.
set -eu
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
mkdir "$dir/src"
cat > "$dir/Cargo.toml" <<MANIFEST
[package]
name = "local-probe"
version = "0.0.0"
edition = "2024"
rust-version = "1.85"
[dependencies]
syntaqs-core = { path = "$PWD/crates/syntaqs-core" }
syntaqs-spin-half = { path = "$PWD/crates/syntaqs-spin-half" }
num-complex = "0.4.6"
MANIFEST
if test -f Cargo.lock; then cp Cargo.lock "$dir"; fi
# Reuse the existing test allocator, including its thread-local switch.
sed '/^use syntaqs_core::{/,/^};/d; /^fn without_allocation/,$d' tests/tests/core_allocation.rs > "$dir/src/main.rs"
cat "$(dirname "$0")/probe.rs" >> "$dir/src/main.rs"
cargo run --release --quiet --manifest-path "$dir/Cargo.toml"
