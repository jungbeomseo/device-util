# Device Util

## Layout

```
index.html     page markup and the card template
style.css      styles
app.js         loads the WASM module, builds cards, Submit / Clear / Copy
wasm/          Rust crate (wasm-bindgen + sha2)
pkg/           built by build.sh; commit it, Pages serves it as-is
build.sh       builds wasm/ into pkg/
.nojekyll      tells Pages to skip Jekyll processing
```

## Build the WASM

One-time setup:

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-pack
```

Then, from the repo root:

```sh
./build.sh
```

This writes `pkg/device_util.js` and `pkg/device_util_bg.wasm`, and deletes
the `pkg/.gitignore` that wasm-pack creates (it contains `*`, which would keep
`pkg/` out of git). Run it again whenever you change `wasm/src/lib.rs`, and
commit the new `pkg/`.

Run the Rust tests with `cargo test --manifest-path wasm/Cargo.toml`.

## Run locally

Browsers won't load WASM from `file://`, so serve the folder:

```sh
python3 -m http.server 8000
# open http://localhost:8000/
```

## Deploy to GitHub Pages

1. Commit everything, including `pkg/`, to the `main` branch.
2. In the repo go to **Settings → Pages**, set **Source** to *Deploy from a branch*,
   branch `main`, folder `/ (root)`, and save.
3. The site is at `https://<username>.github.io/<repo-name>/`.

All paths are relative, so the site works under the `/<repo-name>/` sub-path.
