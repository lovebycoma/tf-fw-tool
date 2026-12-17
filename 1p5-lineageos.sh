#!/bin/sh
# Toss Front 1.5 · LineageOS 23.2 installer launcher (Linux)
# Builds with Rust on the first run (later runs rebuild only what changed). Does not change system settings.
cd "$(dirname "$0")" || exit 1
if command -v cargo >/dev/null 2>&1; then
  exec cargo run --release --quiet --bin 1p5-lineageos -- "$@"
elif [ -x target/release/1p5-lineageos ]; then
  exec target/release/1p5-lineageos "$@"
else
  echo "Rust (cargo) is required. Install it from https://rustup.rs and run this again." >&2
  echo "(Distro packages work too: Arch 'pacman -S rust', Debian/Ubuntu 'apt install cargo')" >&2
  exit 1
fi
