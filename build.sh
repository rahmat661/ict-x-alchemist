#!/usr/bin/env bash
# Cloudflare Pages build entry point.
# The Pages build image does not preinstall a Rust toolchain, so install
# a minimal one via rustup when cargo is missing, then run the generator.
set -euo pipefail

if ! command -v cargo >/dev/null 2>&1; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
    | sh -s -- -y --profile minimal --default-toolchain stable
  # shellcheck disable=SC1091
  . "$HOME/.cargo/env"
fi

cargo run --release
