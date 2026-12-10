use serde::Serialize;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::Command;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, Runtime, State,
};
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession,
    GlobalSystemMediaTransportControlsSessionManager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP,
    VIRTUAL_KEY, VK_MEDIA_NEXT_TRACK, VK_MEDIA_PLAY_PAUSE, VK_MEDIA_PREV_TRACK,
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

fn find_target_session() -> Option<(GlobalSystemMediaTransportControlsSession, bool, String)> {
    let manager = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()
        .ok()?
        .join()
        .ok()?;

    if let Ok(sessions) = manager.GetSessions() {
        for session in sessions {
            let source = session
                .SourceAppUserModelId()
                .map(|s| s.to_string())
                .unwrap_or_default();
            if source.to_lowercase().contains("spotify") {
                return Some((session, true, source));
            }
        }
    }

    if let Ok(current) = manager.GetCurrentSession() {
        let source = current
            .SourceAppUserModelId()
            .map(|s| s.to_string())
            .unwrap_or_default();
        let is_spotify = source.to_lowercase().contains("spotify");
        return Some((current, is_spotify, source));
    }

    None
}

fn send_media_vk(vk: VIRTUAL_KEY) {
    let inputs = [
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: vk,
                    wScan: 0,
                    dwFlags: KEYBD_EVENT_FLAGS(0),
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        },
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: vk,
                    wScan: 0,
                    dwFlags: KEYEVENTF_KEYUP,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        },
    ];
    unsafe {
        let _ = SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
    }
}

#[tauri::command]
fn get_media_status() -> MediaStatus {
    let Some((session, is_spotify, source)) = find_target_session() else {
        return MediaStatus {
            connected: false,
            is_spotify: false,
            title: String::new(),
            artist: String::new(),
            playing: false,
            source: String::new(),
        };
    };

    let playing = session
        .GetPlaybackInfo()
        .and_then(|info| info.PlaybackStatus())
        .map(|status| status == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing)
        .unwrap_or(false);

    let (title, artist) = session
        .TryGetMediaPropertiesAsync()
        .ok()
        .and_then(|op| op.join().ok())
        .map(|props| {
            (
                props.Title().map(|s| s.to_string()).unwrap_or_default(),
                props.Artist().map(|s| s.to_string()).unwrap_or_default(),
            )
        })
        .unwrap_or_default();

    MediaStatus {
        connected: true,
        is_spotify,
        title,
        artist,
        playing,
        source,
    }
}

#[tauri::command]
fn control_media(action: String) -> Result<bool, String> {
    if let Some((session, _, _)) = find_target_session() {
        let result = match action.as_str() {
            "toggle" => session.TryTogglePlayPauseAsync().and_then(|op| op.join()),
            "next" => session.TrySkipNextAsync().and_then(|op| op.join()),
            "prev" => session.TrySkipPreviousAsync().and_then(|op| op.join()),
            _ => return Err(format!("Unsupported media action: {action}")),
        };
        if let Ok(ok) = result {
            if ok {
                return Ok(true);
            }
        }
    }

    match action.as_str() {
        "toggle" => send_media_vk(VK_MEDIA_PLAY_PAUSE),
        "next" => send_media_vk(VK_MEDIA_NEXT_TRACK),
        "prev" => send_media_vk(VK_MEDIA_PREV_TRACK),
        _ => return Err(format!("Unsupported media action: {action}")),
    }

    Ok(true)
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
    Command::new("explorer.exe")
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

    Command::new("explorer.exe")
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
    }
    let label = if running { "Pause Timer" } else { "Start Timer" };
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
            let hide_item = MenuItem::with_id(app, "hide", "Hide to Tray", true, None::<&str>)?;
            let toggle_item =
                MenuItem::with_id(app, "toggle", "Start Timer", true, None::<&str>)?;
            let reset_item =
                MenuItem::with_id(app, "reset", "Reset Timer", true, None::<&str>)?;
            let ontop_item = CheckMenuItem::with_id(
                app,
                "ontop",
                "Always on Top",
                true,
                false,
                None::<&str>,
            )?;
            let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;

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
                .tooltip("Nocturne · 25:00 · Focus Session")
                .menu(&menu)
                .show_menu_on_left_click(false)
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
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        focus_main_window(tray.app_handle());
                    }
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
