#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod artwork;
mod brand;
mod config;
mod discord;
mod player;

use brand::APP_NAME;
use config::{Config, StatusLine};
use player::Track;
use serde::Serialize;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager, RunEvent, WebviewUrl, WebviewWindowBuilder, Wry};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons};

const POLL_INTERVAL: Duration = Duration::from_secs(3);
/// Re-send an unchanged activity now and then, so a restarted Discord picks it up.
const REFRESH_INTERVAL: Duration = Duration::from_secs(30);

#[derive(Serialize, Clone, Default)]
struct Status {
    discord: bool,
    track: Option<String>,
    playing: bool,
    client_id_missing: bool,
}

struct Shared {
    config: Mutex<Config>,
    config_path: PathBuf,
    status: Mutex<Status>,
    paused_until: Mutex<Option<Instant>>,
    /// Set when settings change, so the poller re-sends right away.
    dirty: AtomicBool,
}

type State = Arc<Shared>;

struct Tray {
    now: MenuItem<Wry>,
    info: MenuItem<Wry>,
    share: CheckMenuItem<Wry>,
    pause: MenuItem<Wry>,
}

// ---------- commands for the settings window ----------

#[tauri::command]
fn get_config(state: tauri::State<'_, State>) -> Config {
    state.config.lock().unwrap().clone()
}

#[tauri::command]
fn set_config(app: AppHandle, state: tauri::State<'_, State>, config: Config) {
    let mut current = state.config.lock().unwrap();
    let asked = current.autostart_asked;
    *current = Config { autostart_asked: asked, ..config };
    current.save(&state.config_path);
    let _ = app.state::<Tray>().share.set_checked(current.enabled);
    state.dirty.store(true, Ordering::Relaxed);
}

#[tauri::command]
fn get_status(state: tauri::State<'_, State>) -> Status {
    state.status.lock().unwrap().clone()
}

#[tauri::command]
fn get_autostart(app: AppHandle) -> bool {
    app.autolaunch().is_enabled().unwrap_or(false)
}

#[tauri::command]
fn set_autostart(app: AppHandle, enabled: bool) -> Result<(), String> {
    let launcher = app.autolaunch();
    let result = if enabled { launcher.enable() } else { launcher.disable() };
    result.map_err(|e| e.to_string())
}

// ---------- windows, tray, first run ----------

fn open_settings(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("settings") {
        let _ = window.show();
        let _ = window.set_focus();
        return;
    }
    let _ = WebviewWindowBuilder::new(app, "settings", WebviewUrl::App("index.html".into()))
        .title(format!("{APP_NAME} – Einstellungen"))
        .inner_size(460.0, 580.0)
        .resizable(false)
        .center()
        .focused(true)
        .build();
}

fn build_tray(app: &AppHandle, enabled: bool) -> tauri::Result<()> {
    let now = MenuItem::with_id(app, "now", "Nichts läuft", false, None::<&str>)?;
    let info = MenuItem::with_id(app, "info", "Startet …", false, None::<&str>)?;
    let share = CheckMenuItem::with_id(app, "share", "Status teilen", true, enabled, None::<&str>)?;
    let pause = MenuItem::with_id(app, "pause", "Für 1 Stunde pausieren", true, None::<&str>)?;
    let settings = MenuItem::with_id(app, "settings", "Einstellungen …", true, Some("CmdOrCtrl+,"))?;
    let quit = MenuItem::with_id(app, "quit", format!("{APP_NAME} beenden"), true, Some("CmdOrCtrl+Q"))?;
    let menu = Menu::with_items(
        app,
        &[
            &now,
            &info,
            &PredefinedMenuItem::separator(app)?,
            &share,
            &pause,
            &PredefinedMenuItem::separator(app)?,
            &settings,
            &quit,
        ],
    )?;

    #[cfg(target_os = "macos")]
    let icon = tauri::image::Image::from_bytes(include_bytes!("../icons/tray-template.png"))?;
    #[cfg(not(target_os = "macos"))]
    let icon = app.default_window_icon().cloned().expect("app icon");

    TrayIconBuilder::with_id("main")
        .icon(icon)
        .icon_as_template(cfg!(target_os = "macos"))
        .tooltip(APP_NAME)
        .menu(&menu)
        .on_menu_event(|app, event| {
            let state = app.state::<State>();
            let tray = app.state::<Tray>();
            match event.id().as_ref() {
                "share" => {
                    let mut config = state.config.lock().unwrap();
                    config.enabled = tray.share.is_checked().unwrap_or(!config.enabled);
                    config.save(&state.config_path);
                    state.dirty.store(true, Ordering::Relaxed);
                }
                "pause" => {
                    let mut until = state.paused_until.lock().unwrap();
                    let label = if until.is_some() {
                        *until = None;
                        "Für 1 Stunde pausieren"
                    } else {
                        *until = Some(Instant::now() + Duration::from_secs(3600));
                        "Pause beenden"
                    };
                    let _ = tray.pause.set_text(label);
                    state.dirty.store(true, Ordering::Relaxed);
                }
                "settings" => open_settings(app),
                "quit" => app.exit(0),
                _ => {}
            }
        })
        .build(app)?;

    app.manage(Tray { now, info, share, pause });
    Ok(())
}

fn ask_autostart_once(app: &AppHandle, state: &State) {
    if state.config.lock().unwrap().autostart_asked {
        return;
    }
    let (title, message) = if cfg!(target_os = "macos") {
        (
            format!("{APP_NAME} beim Anmelden öffnen?"),
            "Dann wird dein Discord-Status automatisch geteilt, sobald du Musik hörst. \
             Du kannst das jederzeit in den Einstellungen ändern.",
        )
    } else {
        (
            "Mit Windows starten?".to_string(),
            "Trackbeam startet dann beim Anmelden im Infobereich und teilt deinen Status \
             automatisch. Änderbar in den Einstellungen.",
        )
    };
    let yes = if cfg!(target_os = "macos") { "Automatisch öffnen" } else { "Ja, mit Windows starten" };
    let handle = app.clone();
    let state = state.clone();
    app.dialog()
        .message(message)
        .title(title)
        .buttons(MessageDialogButtons::OkCancelCustom(yes.into(), "Nicht jetzt".into()))
        .show(move |accepted| {
            if accepted {
                let _ = handle.autolaunch().enable();
            }
            let mut config = state.config.lock().unwrap();
            config.autostart_asked = true;
            config.save(&state.config_path);
        });
}

// ---------- presence ----------

fn now_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}

/// Discord accepts 2–128 characters per text field.
fn text(s: &str) -> Option<String> {
    let s = s.trim();
    match s.chars().count() {
        0 => None,
        1 => Some(format!("{s} ")),
        n if n > 128 => Some(s.chars().take(127).chain(['…']).collect()),
        _ => Some(s.to_string()),
    }
}

fn activity(track: &Track, config: &Config, lookup: &artwork::Lookup, start_ms: i64) -> Value {
    // Apple's Search API terms allow cover art only to promote store content,
    // so the cover is shown only together with the "on Apple Music" link.
    let link = lookup.track_url.as_ref().filter(|_| config.show_button);
    let cover = lookup.artwork_url.as_deref().filter(|_| config.show_cover && link.is_some());
    let mut assets = json!({
        "large_image": cover.unwrap_or(brand::DISCORD_ICON_KEY),
        "small_image": brand::DISCORD_ICON_KEY,
        "small_text": if track.playing { APP_NAME } else { "Pausiert" },
    });
    if let Some(album) = text(&track.album) {
        assets["large_text"] = json!(album);
    }
    let mut activity = json!({
        "type": 2, // Listening
        "status_display_type": match config.status_line {
            StatusLine::App => 0,
            StatusLine::Artist => 1,
            StatusLine::Song => 2,
        },
        "details": text(&track.title),
        "state": text(&track.artist),
        "assets": assets,
    });
    // Discord rejects null fields; leave empty ones out.
    if let Some(fields) = activity.as_object_mut() {
        fields.retain(|_, v| !v.is_null());
    }
    if track.playing && track.duration_s > 0.0 {
        activity["timestamps"] = json!({
            "start": start_ms,
            "end": start_ms + (track.duration_s * 1000.0) as i64,
        });
    }
    if let Some(url) = link {
        activity["buttons"] = json!([{ "label": brand::LISTEN_BUTTON_LABEL, "url": url }]);
    }
    activity
}

fn poll_loop(app: AppHandle, state: State) {
    player::init_thread();
    let mut discord = discord::Discord::new(brand::DISCORD_CLIENT_ID);
    // (track key, playing, start ms) of what Discord currently shows.
    let mut shown: Option<(String, bool, i64)> = None;
    let mut sent_at = Instant::now();
    let mut cleared = false;
    // (track key + whether the link is wanted, result). No request to Apple
    // at all while the "Auf Apple Music anhören" button is switched off.
    let mut cache: Option<(String, artwork::Lookup)> = None;
    let mut menu_text = (String::new(), String::new());

    loop {
        let config = state.config.lock().unwrap().clone();
        let paused = state.paused_until.lock().unwrap().is_some_and(|t| t > Instant::now());
        let force = state.dirty.swap(false, Ordering::Relaxed);
        let track = player::now_playing();
        let visible = track
            .as_ref()
            .filter(|t| config.enabled && !paused && (t.playing || !config.hide_on_pause));

        match visible {
            Some(t) => {
                let key = format!("{}\u{1f}{}\u{1f}{}", t.title, t.artist, t.album);
                let start_ms = now_ms() - (t.position_s * 1000.0) as i64;
                let changed = match &shown {
                    Some((k, playing, start)) => {
                        *k != key || *playing != t.playing || (t.playing && (start - start_ms).abs() > 3000)
                    }
                    None => true,
                };
                if changed || force || !discord.connected() || sent_at.elapsed() > REFRESH_INTERVAL {
                    let cache_key = format!("{key}\u{1f}{}", config.show_button);
                    if cache.as_ref().map(|(k, _)| k) != Some(&cache_key) {
                        let found = if config.show_button {
                            artwork::lookup(&t.artist, &t.title, &t.album, brand::STORE_COUNTRY)
                        } else {
                            artwork::Lookup::default()
                        };
                        cache = Some((cache_key, found));
                    }
                    let lookup = &cache.as_ref().unwrap().1;
                    let ok = discord.set_activity(Some(activity(t, &config, lookup, start_ms))).is_ok();
                    shown = ok.then(|| (key, t.playing, start_ms));
                    sent_at = Instant::now();
                    cleared = false;
                }
            }
            None => {
                if !cleared || force {
                    cleared = discord.set_activity(None).is_ok();
                    shown = None;
                }
            }
        }

        let status = Status {
            discord: discord.connected(),
            track: track.as_ref().map(|t| format!("{} – {}", t.title, t.artist)),
            playing: track.as_ref().is_some_and(|t| t.playing),
            client_id_missing: brand::DISCORD_CLIENT_ID.is_empty(),
        };
        let now_line = status.track.clone().map_or("Nichts läuft".to_string(), |s| {
            if s.chars().count() > 48 { s.chars().take(47).chain(['…']).collect() } else { s }
        });
        let info_line = if status.client_id_missing {
            "Discord-App-ID fehlt"
        } else if !config.enabled {
            "Teilen ist aus"
        } else if paused {
            "Pausiert"
        } else if !status.discord {
            "Discord nicht gefunden"
        } else if visible.is_some() {
            "● Wird in Discord geteilt"
        } else {
            "Verbunden mit Discord"
        }
        .to_string();
        if menu_text != (now_line.clone(), info_line.clone()) {
            let tray = app.state::<Tray>();
            let _ = tray.now.set_text(&now_line);
            let _ = tray.info.set_text(&info_line);
            menu_text = (now_line, info_line);
        }
        *state.status.lock().unwrap() = status;

        std::thread::sleep(POLL_INTERVAL);
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| open_settings(app)))
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, None))
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            get_config,
            set_config,
            get_status,
            get_autostart,
            set_autostart
        ])
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let config_path = app.path().app_config_dir()?.join("config.json");
            let config = Config::load(&config_path);
            let state: State = Arc::new(Shared {
                config: Mutex::new(config.clone()),
                config_path,
                status: Mutex::new(Status::default()),
                paused_until: Mutex::new(None),
                dirty: AtomicBool::new(false),
            });
            app.manage(state.clone());

            let handle = app.handle().clone();
            build_tray(&handle, config.enabled)?;
            ask_autostart_once(&handle, &state);
            // Used by CI to take screenshots of the settings window.
            if std::env::var_os("TRACKBEAM_OPEN_SETTINGS").is_some() {
                open_settings(&handle);
            }
            std::thread::spawn(move || poll_loop(handle, state));
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("failed to start Trackbeam")
        .run(|_app, event| {
            // Closing the settings window must not quit the tray app.
            if let RunEvent::ExitRequested { api, code, .. } = event {
                if code.is_none() {
                    api.prevent_exit();
                }
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_respects_discord_limits() {
        assert_eq!(text(""), None);
        assert_eq!(text("A").unwrap().chars().count(), 2);
        assert_eq!(text(&"x".repeat(300)).unwrap().chars().count(), 128);
    }

    #[test]
    fn activity_shape() {
        let track = Track {
            title: "Song".into(),
            artist: "Artist".into(),
            album: "Album".into(),
            duration_s: 200.0,
            position_s: 10.0,
            playing: true,
        };
        let lookup = artwork::Lookup {
            artwork_url: Some("https://example.com/a.jpg".into()),
            track_url: Some("https://music.apple.com/x".into()),
        };
        // Covers are off by default.
        let plain = activity(&track, &Config::default(), &lookup, 1_000);
        assert_eq!(plain["assets"]["large_image"], brand::DISCORD_ICON_KEY);
        assert_eq!(plain["buttons"][0]["label"], brand::LISTEN_BUTTON_LABEL);

        let with_cover = Config { show_cover: true, ..Config::default() };
        let a = activity(&track, &with_cover, &lookup, 1_000);
        assert_eq!(a["type"], 2);
        assert_eq!(a["status_display_type"], 2);
        assert_eq!(a["timestamps"]["end"], 201_000);
        assert_eq!(a["buttons"][0]["label"], brand::LISTEN_BUTTON_LABEL);
        assert_eq!(a["assets"]["large_image"], "https://example.com/a.jpg");

        // Without the Apple Music link, no cover either.
        let config = Config { show_button: false, show_cover: true, ..Config::default() };
        let b = activity(&track, &config, &lookup, 1_000);
        assert_eq!(b["assets"]["large_image"], brand::DISCORD_ICON_KEY);
        assert!(b.get("buttons").is_none());
    }
}
