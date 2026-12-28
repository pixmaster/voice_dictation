use std::path::Path;

use anyhow::Result;
use serde::{Deserialize, Serialize};
use stt_core::i18n::Lang;

use crate::mic::Microphone;

/// Language value meaning "detect from the recording".
pub const AUTO: &str = "auto";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Auto-detection confuses similar languages in short phrases, so a language is set by default.
    pub lang: String,
    /// Insert the text into the active field, not just the clipboard.
    pub paste: bool,
    /// The selected microphone. `None`: the system default.
    pub mic: Option<Microphone>,
    /// Global hotkey, for example `Ctrl+Alt+D`. An empty string means it is off.
    pub hotkey: String,
    /// Record while the combination is held. Otherwise one press starts recording and another ends it.
    pub hotkey_hold: bool,
    /// Code of the interface language. An empty string means the system language.
    pub ui_lang: String,
    /// Position of the button on the screen (physical pixels).
    pub position: Option<(i32, i32)>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            lang: "ru".into(),
            paste: true,
            mic: None,
            hotkey: "Ctrl+Alt+D".into(),
            hotkey_hold: false,
            ui_lang: String::new(),
            position: None,
        }
    }
}

impl Settings {
    pub fn ui_lang(&self) -> Lang {
        Lang::from_tag(&self.ui_lang).unwrap_or_else(Lang::system)
    }

    /// If the file is missing or damaged, returns the default settings.
    pub fn load(path: &Path) -> Settings {
        std::fs::read(path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        Ok(std::fs::write(path, serde_json::to_vec_pretty(self)?)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn survives_round_trip_and_bad_files() {
        let path = std::env::temp_dir().join(format!("stt-settings-{}", std::process::id())).join("s.json");
        assert_eq!(Settings::load(&path), Settings::default());
        let s = Settings {
            lang: "uk".into(),
            paste: false,
            mic: Some(Microphone { id: "wasapi:{1}".into(), name: "Микрофон".into() }),
            hotkey: String::new(),
            hotkey_hold: true,
            ui_lang: "en".into(),
            position: Some((-5, 7)),
        };
        s.save(&path).unwrap();
        assert_eq!(Settings::load(&path), s);
        // a file from an earlier version, without the new fields
        std::fs::write(&path, r#"{"lang":"en","paste":false,"position":[1,2]}"#).unwrap();
        let old = Settings { lang: "en".into(), paste: false, position: Some((1, 2)), ..Settings::default() };
        assert_eq!(Settings::load(&path), old);
        std::fs::write(&path, "{").unwrap();
        assert_eq!(Settings::load(&path), Settings::default());
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }
}
