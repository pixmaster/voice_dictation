#!/usr/bin/env bash
# Linux build: on Linux itself or from Windows through WSL (npm run build:linux).
# Output: dist/voice-dictation-linux-x86_64.tar.gz
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
# Not target/: it may hold a Windows build, and WSL is also slow on a Windows drive.
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.cache/voice-dictation/target}"

need=(libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev libasound2-dev build-essential pkg-config)
if ! command -v cargo >/dev/null || ! pkg-config --exists webkit2gtk-4.1 ayatana-appindicator3-0.1 alsa 2>/dev/null; then
  echo "Нужны Rust (https://rustup.rs) и пакеты: sudo apt install ${need[*]}" >&2
  exit 1
fi

cargo build --release -p stt-app -p stt-cli

name="voice-dictation-linux-$(uname -m)"
stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT
mkdir -p "$stage/$name/models" dist
cp "$CARGO_TARGET_DIR"/release/{voice-dictation,stt} LICENSE "$stage/$name/"
cp tinyasr/models/{en-ru-uk.tzf,silero_vad.onnx,tinylid.bin,tinypar.tpar}.gz "$stage/$name/models/"
tar -C "$stage" -czf "dist/$name.tar.gz" "$name"
ls -lh "dist/$name.tar.gz"
