# Nocturne

A clean, dark-mode Pomodoro study timer and to-do desktop app built with **Tauri v2** and **Rust**, available for both **Windows** and **macOS**.

## Features

- **Pomodoro Timer**
  - **Focus**, **Short Break**, and **Long Break** modes with a 4-session cycle indicator and daily session counter
  - Click the countdown digits directly (or open **Settings**) to edit durations
  - Optional auto-start breaks/focus, completion chime, and native desktop notifications
  - `Space` shortcut to start/pause

- **3 Clock Styles + Mechanical Sounds**
  - **Ring**: Minimal circular SVG progress ring
  - **Flip**: Retro 3D split-flap clock with synthesized mechanical flip sounds
  - **Pendulum**: Traditional analog regulator dial with a swinging pendulum and alternating tick-tock escapement sounds
  - Independent mute/unmute toggle for clock sounds

- **6 Dark Themes**
  - **Obsidian**, **Midnight**, **Forest**, **Amber**, **Rose**, and **Arctic**

- **Study Tasks To-Do List**
  - Add tasks with estimated Pomodoro counts, pin an active study task under the timer, double-click to edit, filter (**All / Active / Done**), and persist everything in `localStorage`

- **Music Side Panel & Spotify Integration**
  - Link any Spotify playlist, album, or track URL/URI (plus quick study presets) via the dark Spotify embed player
  - Native **Previous / Play-Pause / Next** media controls and Now Playing status (Windows Media Session / macOS AppleScript for Spotify & Apple Music)
  - Built-in offline **Focus Ambience** (Brown Noise, Soft Rain, Warm Hum) with volume control

- **Desktop App Extras**
  - **Always on Top** (`Pin`) toggle
  - **System Tray (Windows)** / **Menu Bar (macOS)** with live countdown and timer controls

## Repository Structure

- [`Nocturne-Windows/`](Nocturne-Windows) — Windows Tauri project and signed `Nocturne.exe`
- [`Nocturne-macOS/`](Nocturne-macOS) — macOS Tauri project, `.icns` icons, AppleScript media controls, and `build-macos.sh`
- [`.github/workflows/build-macos.yml`](.github/workflows/build-macos.yml) — GitHub Actions workflow to build the Universal macOS `.app` and `.dmg`
