#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")"

echo "==> Checking macOS build prerequisites..."
if ! xcode-select -p >/dev/null 2>&1; then
  echo "Xcode Command Line Tools are required. Installing..."
  xcode-select --install || true
  echo "Finish the Xcode Command Line Tools prompt and re-run this script."
  exit 1
fi

if ! command -v node >/dev/null 2>&1; then
  echo "Error: Node.js is not installed. Install it via https://nodejs.org or 'brew install node'."
  exit 1
fi

if ! command -v cargo >/dev/null 2>&1; then
  echo "Error: Rust/Cargo is not installed. Install via: curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
  exit 1
fi

echo "==> Installing npm dependencies..."
npm install

echo "==> Building Nocturne (.app and .dmg)..."
npm run build

APP_PATH="src-tauri/target/release/bundle/macos/Nocturne.app"
if [ -d "$APP_PATH" ] && [ -z "${APPLE_SIGNING_IDENTITY:-}" ]; then
  echo "==> Applying ad-hoc macOS code signature..."
  codesign --force --deep --sign - "$APP_PATH"
fi

echo "==> Done! Outputs:"
ls -lh src-tauri/target/release/bundle/macos/ 2>/dev/null || true
ls -lh src-tauri/target/release/bundle/dmg/ 2>/dev/null || true
