# Nocturne for macOS

Dark-mode Pomodoro study timer, study to-do list, 3 clock styles (**Ring**, **Flip**, **Pendulum**) with mechanical Web Audio sounds, 6 dark themes, and a Music side panel with Spotify / Apple Music controls and offline ambient soundscapes.

## Option 1: Build directly on a Mac

Prerequisites:
- Xcode Command Line Tools (`xcode-select --install`)
- Node.js (`brew install node`)
- Rust (`curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`)

Run:
```bash
chmod +x build-macos.sh
./build-macos.sh
```

Outputs will be created at:
- `src-tauri/target/release/bundle/macos/Nocturne.app`
- `src-tauri/target/release/bundle/dmg/Nocturne_1.0.0_*.dmg`

## Option 2: Build in the cloud via GitHub Actions (Universal Apple Silicon + Intel)

1. Push the `Nocturne-macOS` folder contents to a GitHub repository.
2. Open the **Actions** tab → **Build Nocturne (macOS)** → **Run workflow** (or push to `main`).
3. Download the **Nocturne-macOS** artifact containing the Universal `.dmg` and `.app`.

> Note on Spotify / Apple Music controls: macOS may ask once for Automation permission the first time Nocturne sends Play/Pause/Next/Previous to Spotify or Apple Music via AppleScript.
