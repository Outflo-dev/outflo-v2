#!/usr/bin/env bash
set -euo pipefail

export PATH="$HOME/.cargo/bin:$PATH"

if ! command -v rustup >/dev/null 2>&1; then
    installer="$(mktemp)"
    trap 'rm -f "$installer"' EXIT
    curl --proto '=https' --tlsv1.2 -fsSL https://sh.rustup.rs -o "$installer"
    sh "$installer" -y --profile minimal --default-toolchain 1.100.0 --no-modify-path
fi

rustup toolchain install 1.100.0 --profile minimal

cargo +1.100.0 build --locked --release \
    --manifest-path receiving/Cargo.toml \
    --target-dir receiving/target

test -x receiving/target/release/receiving

npm run build
