# Nocturne

A clean, dark-mode Pomodoro study timer and to-do app built with **Tauri v2** (Windows & macOS), **Capacitor** (Android & iOS), and **HTML/CSS/JS** (Web).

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

- **Music Side Panel & Spotify Account Integration**
  - **Connect Spotify Account (OAuth 2.0 PKCE)**: sign in securely on Mobile, Web, and Desktop to view your Spotify profile, browse & play your personal playlists, see live Now Playing + album art, and control playback (Play/Pause, Previous, Next) via Spotify Connect Web API
  - Link any Spotify playlist, album, or track URL/URI (plus quick study presets) via the dark Spotify embed player
  - Native **Previous / Play-Pause / Next** media controls and Now Playing status (Windows Media Session / macOS AppleScript for Spotify & Apple Music)
  - Built-in offline **Focus Ambience** (Brown Noise, Soft Rain, Warm Hum) with volume control

- **Android & iOS Mobile App (`Nocturne-Mobile/`)**
  - Native Capacitor Android & iOS projects with bottom tab navigation (`Timer`, `Tasks`, `Music`), safe-area insets, local completion notifications, haptic feedback, and deep-link Spotify OAuth (`com.nocturne.study://spotify-callback`)

- **Desktop App Extras**
  - **Always on Top** (`Pin`) toggle
  - **System Tray (Windows)** / **Menu Bar (macOS)** with live countdown and timer controls

## Repository Structure

- [`docs/`](docs) — Nocturne landing page (`index.html`) + live browser Web App (`app.html`) for GitHub Pages
- [`Nocturne-Mobile/`](Nocturne-Mobile) — Capacitor Android & iOS mobile app (`android/`, `ios/`, `www/`)
- [`Nocturne-Windows/`](Nocturne-Windows) — Windows Tauri project and signed `Nocturne.exe`
- [`Nocturne-macOS/`](Nocturne-macOS) — macOS Tauri project, `.icns` icons, AppleScript media controls, and `build-macos.sh`
- [`.github/workflows/build-android.yml`](.github/workflows/build-android.yml) — GitHub Actions workflow to build Android Debug & Release `.apk`
- [`.github/workflows/build-ios.yml`](.github/workflows/build-ios.yml) — GitHub Actions workflow to build iOS `.app` and unsigned `.ipa`
- [`.github/workflows/build-macos.yml`](.github/workflows/build-macos.yml) — GitHub Actions workflow to build the Universal macOS `.app` and `.dmg`

## Spotify Account Setup (OAuth PKCE)

1. Open [Spotify Developer Dashboard](https://developer.spotify.com/dashboard) and create an app.
2. Under **Redirect URIs**, add the URI shown in Nocturne's **Spotify Account → Setup** panel:
   - **Android & iOS**: `com.nocturne.study://spotify-callback`
   - **Windows & macOS**: `http://127.0.0.1:43821/callback`
   - **Web App**: `https://<your-domain>/app.html` (exact page URL)
3. Copy your **Client ID** into Nocturne's **Spotify Account → Setup** box, click **Save**, then click **Connect Spotify Account**.

## GitHub Pages Setup

1. Make sure the repository is **Public** (free GitHub accounts require a public repository for GitHub Pages).
2. Open **Settings → Pages → Build and deployment**.
3. Set **Source** to **Deploy from a branch**, **Branch** to `main`, and **Folder** to `/docs`, then click **Save**.
4. Your site will be live at `https://simonrileyyy275.github.io/Nocturne-Study-Tracker/`.
