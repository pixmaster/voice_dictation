//! The settings window and everything that changes the settings.

use std::path::PathBuf;
use std::sync::Mutex;

use serde::Serialize;
use stt_core::i18n::{self, Lang};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

use crate::mic::{self, Microphone};
use crate::settings::Settings;
use crate::text::text;
use crate::{AppMenu, hotkey, langs};

pub const WINDOW: &str = "settings";

/// Everything the settings window shows.
#[derive(Serialize)]
pub struct View {
    settings: Settings,
    mics: Vec<Microphone>,
    langs: [(&'static str, &'static str); 5],
    ui_langs: Vec<(&'static str, &'static str)>,
    hotkey_active: bool,
}

#[derive(Serialize)]
pub struct HotkeyStatus {
    keys: String,
    hold: bool,
    active: bool,
}

/// Opens the settings window, or shows it if it is already open.
pub fn open(app: &AppHandle) {
    let app = app.clone();
    // The window must not be created in a menu handler: on Windows, WebView2 waits for the same thread and hangs.
    std::thread::spawn(move || {
        if let Some(window) = app.get_webview_window(WINDOW) {
            let _ = window.unminimize();
            let _ = window.set_focus();
            return;
        }
        let built = WebviewWindowBuilder::new(&app, WINDOW, WebviewUrl::App("settings.html".into()))
            .title(text().settings_title)
            // Wide enough for one line per setting in every language: otherwise the rows jump when it is switched.
            .inner_size(640.0, 490.0)
            .min_inner_size(360.0, 300.0)
            .maximizable(false)
            .focused(!cfg!(feature = "fake-mic"))
            .build();
        if let Err(e) = built {
            eprintln!("the settings window did not open: {e}");
        }
    });
}

#[tauri::command(async)]
pub fn settings_view(app: AppHandle) -> View {
    let settings = current(&app);
    let hotkey_active = hotkey::is_active(&app, &settings.hotkey);
    let ui_langs = [("", text().system_language)].into_iter().chain(Lang::ALL.map(|l| (l.code(), l.name()))).collect();
    View { settings, mics: mic::list(), langs: langs(), ui_langs, hotkey_active }
}

/// Saves what was chosen in the window. If the new combination cannot be enabled, the previous one stays.
#[tauri::command(async)]
pub fn save_settings(app: AppHandle, settings: Settings) -> Result<(), String> {
    let old = current(&app).hotkey;
    if let Err(e) = hotkey::set(&app, &settings.hotkey) {
        let _ = hotkey::set(&app, &old);
        return Err(e);
    }
    // The settings window may only know an outdated position of the button.
    update(&app, |s| *s = Settings { position: s.position, ..settings });
    Ok(())
}

/// While the user is choosing a new combination, the old one must not start recording.
#[tauri::command(async)]
pub fn pause_hotkey(app: AppHandle, paused: bool) {
    let keys = if paused { String::new() } else { current(&app).hotkey };
    let _ = hotkey::set(&app, &keys);
}

#[tauri::command(async)]
pub fn hotkey_status(app: AppHandle) -> HotkeyStatus {
    let Settings { hotkey: keys, hotkey_hold: hold, .. } = current(&app);
    HotkeyStatus { active: hotkey::is_active(&app, &keys), keys, hold }
}

pub fn current(app: &AppHandle) -> Settings {
    app.state::<Mutex<Settings>>().lock().unwrap().clone()
}

/// Changes the settings, writes them to disk and updates the menu and windows.
pub fn update(app: &AppHandle, change: impl FnOnce(&mut Settings)) {
    let settings = {
        let state = app.state::<Mutex<Settings>>();
        let mut settings = state.lock().unwrap();
        change(&mut settings);
        settings.clone()
    };
    if let Err(e) = settings.save(&path(app)) {
        eprintln!("the settings are not saved: {e:#}");
    }
    i18n::set(settings.ui_lang());
    app.state::<AppMenu>().sync(&settings);
    if let Some(window) = app.get_webview_window(WINDOW) {
        let _ = window.set_title(text().settings_title);
    }
    let _ = app.emit("settings", ());
}

pub fn path(app: &AppHandle) -> PathBuf {
    app.path().app_config_dir().unwrap_or_else(|_| ".".into()).join("settings.json")
}

/// Up to version 0.1.3 the identifier, and so the settings folder, was `local.voice-dictation`.
pub fn move_from_old_folder(app: &AppHandle) {
    // The test copy has its own suffix, so it does not take the settings of the main program.
    let old = app.config().identifier.replace("io.github.pixmaster.voicedictation", "local.voice-dictation");
    let Ok(dir) = app.path().config_dir() else { return };
    if let Err(e) = Settings::relocate(&dir.join(old).join("settings.json"), &path(app)) {
        eprintln!("the settings are not moved from the old folder: {e:#}");
    }
}
