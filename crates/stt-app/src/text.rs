//! Everything the widget shows. Each language has its own file; a missing translation does not compile.

mod en;
mod ru;
mod sk;

use serde::Serialize;
use stt_core::i18n::{self, Lang};

pub struct Text {
    // menu and windows
    pub auto: &'static str,
    pub paste: &'static str,
    pub settings: &'static str,
    pub quit: &'static str,
    pub settings_title: &'static str,
    pub system_language: &'static str,
    // recognition
    pub no_speech: &'static str,
    // microphone
    pub mic_lost: fn(error: &str) -> String,
    pub mic_format: fn(format: &str) -> String,
    pub mic_open: &'static str,
    pub mic_start: &'static str,
    pub mic_missing: fn(name: &str) -> String,
    pub mic_none: &'static str,
    pub mic_denied: &'static str,
    // hotkey
    pub hotkey_busy: fn(keys: &str) -> String,
    pub hotkey_unknown: fn(keys: &str) -> String,
    pub hotkey_types: &'static str,
    pub hotkey_reserved: &'static str,
    // pasting
    pub clipboard_unavailable: &'static str,
    pub clipboard_busy: &'static str,
    pub keys_held: &'static str,
    #[cfg_attr(not(windows), allow(dead_code))]
    pub paste_blocked: &'static str,
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub no_x11: &'static str,
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub no_latin_v: &'static str,
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub no_free_keys: &'static str,
    pub ui: Ui,
}

/// Texts for the pages in `ui/`. A page puts the combination in place of `{keys}` by itself.
#[derive(Serialize)]
pub struct Ui {
    pub lang: &'static str,
    // button
    pub record: &'static str,
    pub loading: &'static str,
    pub recording: &'static str,
    pub processing: &'static str,
    pub idle: &'static str,
    pub idle_press: &'static str,
    pub idle_hold: &'static str,
    pub idle_busy: &'static str,
    // settings
    pub settings: &'static str,
    pub mic: &'static str,
    pub mic_default: &'static str,
    pub mic_missing: &'static str,
    pub hotkey: &'static str,
    pub hotkey_none: &'static str,
    pub hotkey_off: &'static str,
    pub hotkey_capture: &'static str,
    pub hotkey_busy: &'static str,
    pub mode: &'static str,
    pub mode_press: &'static str,
    pub mode_hold: &'static str,
    pub speech_language: &'static str,
    pub paste: &'static str,
    pub clipboard: &'static str,
    pub trailing_space: &'static str,
    pub ui_language: &'static str,
    pub saved: &'static str,
}

pub fn text() -> &'static Text {
    match i18n::current() {
        Lang::En => &en::TEXT,
        Lang::Ru => &ru::TEXT,
        Lang::Sk => &sk::TEXT,
    }
}

#[tauri::command]
pub fn ui_text() -> &'static Ui {
    &text().ui
}
