use serde::Serialize;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::Command;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem},
    tray::TrayIconBuilder,
    AppHandle, Emitter, Manager, Runtime, State,
};

struct TrayState<R: Runtime> {
    toggle_item: MenuItem<R>,
    ontop_item: CheckMenuItem<R>,
    always_on_top: Mutex<bool>,
}

#[derive(Serialize)]
struct MediaStatus {
    connected: bool,
    is_spotify: bool,
    title: String,
    artist: String,
    playing: bool,
    source: String,
}

fn focus_main_window<R: Runtime>(app: &AppHandle<R>) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

fn run_applescript(script: &str) -> Option<String> {
    let output = Command::new("osascript")
        .arg("-e")
        .arg(script)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

#[tauri::command]
fn get_media_status() -> MediaStatus {
    // Query Spotify first, then fall back to Apple Music if running
    let script = r#"
if application "Spotify" is running then
  tell application "Spotify"
    set st to (player state as string)
    try
      set tr to name of current track
      set ar to artist of current track
    on error
      set tr to ""
      set ar to ""
    end try
    return "spotify||" & st & "||" & tr & "||" & ar
  end tell
else if application "Music" is running then
  tell application "Music"
    set st to (player state as string)
    try
      set tr to name of current track
      set ar to artist of current track
    on error
      set tr to ""
      set ar to ""
    end try
    return "music||" & st & "||" & tr & "||" & ar
  end tell
else
  return "none"
end if
"#;

    if let Some(out) = run_applescript(script) {
        let parts: Vec<&str> = out.splitn(4, "||").collect();
        if parts.len() == 4 {
            let source = parts[0].to_string();
            let is_spotify = source == "spotify";
            let playing = parts[1].eq_ignore_ascii_case("playing");
            return MediaStatus {
                connected: true,
                is_spotify,
                title: parts[2].to_string(),
                artist: parts[3].to_string(),
                playing,
                source,
            };
        }
    }

    MediaStatus {
        connected: false,
        is_spotify: false,
        title: String::new(),
        artist: String::new(),
        playing: false,
        source: String::new(),
    }
}

#[tauri::command]
fn control_media(action: String) -> Result<bool, String> {
    let cmd = match action.as_str() {
        "toggle" => "playpause",
        "next" => "next track",
        "prev" => "previous track",
        _ => return Err(format!("Unsupported media action: {action}")),
    };

    let script = format!(
        r#"
if application "Spotify" is running then
  tell application "Spotify" to {cmd}
  return "ok"
else if application "Music" is running then
  tell application "Music" to {cmd}
  return "ok"
end if
return "none"
"#
    );

    match run_applescript(&script) {
        Some(res) if res == "ok" => Ok(true),
        _ => Err("Neither Spotify nor Apple Music is currently running".to_string()),
    }
}

#[tauri::command]
fn open_external_url(url: String) -> Result<(), String> {
    let trimmed = url.trim();
    if !(trimmed.starts_with("https://open.spotify.com/")
        || trimmed.starts_with("https://accounts.spotify.com/")
        || trimmed.starts_with("spotify:"))
    {
        return Err("Only Spotify URLs or spotify: URIs are allowed".to_string());
    }
    Command::new("open")
        .arg(trimmed)
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn start_spotify_oauth<R: Runtime>(app: AppHandle<R>, auth_url: String) -> Result<(), String> {
    let trimmed = auth_url.trim().to_string();
    if !trimmed.starts_with("https://accounts.spotify.com/authorize") {
        return Err("Invalid Spotify authorization URL".to_string());
    }

    let listener = TcpListener::bind("127.0.0.1:43821")
        .map_err(|e| format!("Could not start local OAuth callback server on port 43821: {e}"))?;
    let _ = listener.set_nonblocking(true);

    Command::new("open")
        .arg(&trimmed)
        .spawn()
        .map_err(|e| format!("Failed to open browser: {e}"))?;

    std::thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(180);
        while Instant::now() < deadline {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
                    let mut buf = [0u8; 4096];
                    let n = stream.read(&mut buf).unwrap_or(0);
                    let req = String::from_utf8_lossy(&buf[..n]);
                    let path = req
                        .lines()
                        .next()
                        .and_then(|line| line.split_whitespace().nth(1))
                        .unwrap_or("/");

                    if path.starts_with("/callback") {
                        let callback_url = format!("http://127.0.0.1:43821{path}");
                        let body = "<!doctype html><html><body style=\"background:#0b0e14;color:#e6ebf5;font-family:system-ui,sans-serif;display:grid;place-items:center;height:100vh;margin:0;\"><div style=\"text-align:center;padding:28px;border:1px solid #252e40;border-radius:16px;background:#131822;\"><h2 style=\"margin:0 0 8px;color:#1db954;\">Spotify Connected</h2><p style=\"margin:0;color:#8b95a8;\">You can close this tab and return to Nocturne.</p></div></body></html>";
                        let response = format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                            body.len(),
                            body
                        );
                        let _ = stream.write_all(response.as_bytes());
                        let _ = stream.flush();
                        let _ = app.emit("spotify-oauth-callback", callback_url);
                        focus_main_window(&app);
                        break;
                    } else {
                        let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nConnection: close\r\n\r\n");
                    }
                }
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(120));
                }
                Err(_) => break,
            }
        }
    });

    Ok(())
}

#[tauri::command]
fn update_tray_status<R: Runtime>(
    app: AppHandle<R>,
    tray_state: State<'_, TrayState<R>>,
    time_str: String,
    mode_str: String,
    running: bool,
) {
    if let Some(tray) = app.tray_by_id("main-tray") {
        let status = if running { "Running" } else { "Paused" };
        let tooltip = format!("Nocturne · {time_str} · {mode_str} ({status})");
        let _ = tray.set_tooltip(Some(&tooltip));
        let _ = tray.set_title(Some(&format!(" {time_str}")));
    }
    let label = if running {
        "Pause Timer"
    } else {
        "Start Timer"
    };
    let _ = tray_state.toggle_item.set_text(label);
}

#[tauri::command]
fn set_always_on_top<R: Runtime>(
    app: AppHandle<R>,
    tray_state: State<'_, TrayState<R>>,
    enabled: bool,
) -> Result<bool, String> {
    if let Some(window) = app.get_webview_window("main") {
        window
            .set_always_on_top(enabled)
            .map_err(|e| e.to_string())?;
    }
    if let Ok(mut guard) = tray_state.always_on_top.lock() {
        *guard = enabled;
    }
    let _ = tray_state.ontop_item.set_checked(enabled);
    Ok(enabled)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            let show_item = MenuItem::with_id(app, "show", "Show Window", true, None::<&str>)?;
            let hide_item = MenuItem::with_id(app, "hide", "Hide to Menu Bar", true, None::<&str>)?;
            let toggle_item = MenuItem::with_id(app, "toggle", "Start Timer", true, None::<&str>)?;
            let reset_item = MenuItem::with_id(app, "reset", "Reset Timer", true, None::<&str>)?;
            let ontop_item =
                CheckMenuItem::with_id(app, "ontop", "Always on Top", true, false, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Quit Nocturne", true, None::<&str>)?;

            let sep1 = PredefinedMenuItem::separator(app)?;
            let sep2 = PredefinedMenuItem::separator(app)?;

            let menu = Menu::with_items(
                app,
                &[
                    &show_item,
                    &hide_item,
                    &sep1,
                    &toggle_item,
                    &reset_item,
                    &ontop_item,
                    &sep2,
                    &quit_item,
                ],
            )?;

            app.manage(TrayState {
                toggle_item,
                ontop_item,
                always_on_top: Mutex::new(false),
            });

            let icon = app
                .default_window_icon()
                .cloned()
                .expect("default window icon must be set");

            TrayIconBuilder::with_id("main-tray")
                .icon(icon)
                .title(" 25:00")
                .tooltip("Nocturne · 25:00 · Focus Session")
                .menu(&menu)
                .show_menu_on_left_click(true)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => focus_main_window(app),
                    "hide" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.hide();
                        }
                    }
                    "toggle" => {
                        let _ = app.emit("tray-toggle-timer", ());
                    }
                    "reset" => {
                        let _ = app.emit("tray-reset-timer", ());
                    }
                    "ontop" => {
                        let state = app.state::<TrayState<tauri::Wry>>();
                        let next = {
                            let mut guard = state.always_on_top.lock().unwrap();
                            *guard = !*guard;
                            *guard
                        };
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.set_always_on_top(next);
                        }
                        let _ = state.ontop_item.set_checked(next);
                        let _ = app.emit("always-on-top-changed", next);
                    }
                    "quit" => {
                        app.exit(0);
                    }
                    _ => {}
                })
                .build(app)?;

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            update_tray_status,
            set_always_on_top,
            get_media_status,
            control_media,
            open_external_url,
            start_spotify_oauth
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
