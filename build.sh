#!/bin/sh
# Builds the Rust crate in wasm/ into pkg/, which GitHub Pages serves as-is.
# Needs: rustup target add wasm32-unknown-unknown, and wasm-pack.
set -e
cd "$(dirname "$0")"

wasm-pack build wasm --release --target web --out-dir ../pkg --no-typescript

# wasm-pack writes pkg/.gitignore containing "*", which would stop git from
# committing pkg/ and leave Pages with no WASM to serve.
rm -f pkg/.gitignore

echo "Built pkg/. Commit it along with the rest of the site."
