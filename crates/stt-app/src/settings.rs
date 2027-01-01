use std::path::Path;

use anyhow::Result;
use serde::{Deserialize, Serialize};
use stt_core::i18n::{self, Lang};

use crate::langs;
use crate::mic::Microphone;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Language of speech. On first launch it is chosen by the system one, not `AUTO`: auto-detection confuses
    /// similar languages in short phrases.
    pub lang: String,
    /// Insert the text into the active field, not just the clipboard.
    pub paste: bool,
    /// Insert through the clipboard. Otherwise the text is typed, and the clipboard keeps what it had.
    /// Without `paste` the clipboard is the only way out, so this has no effect.
    pub clipboard: bool,
    /// End the text with a space, so that the next dictation does not stick to it.
    pub trailing_space: bool,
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
            lang: speech_lang(&i18n::system_code()).into(),
            paste: true,
            clipboard: true,
            trailing_space: false,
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

    /// Moves the file to a new place, unless there is one already. The old folder is removed if nothing else is in it.
    pub fn relocate(old: &Path, new: &Path) -> Result<()> {
        if new.exists() || !old.exists() {
            return Ok(());
        }
        if let Some(dir) = new.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::rename(old, new)?;
        if let Some(dir) = old.parent() {
            let _ = std::fs::remove_dir(dir);
        }
        Ok(())
    }
}

/// The language of speech for a system language, or English if the model does not know it.
fn speech_lang(system: &str) -> &'static str {
    langs().into_iter().map(|(code, _)| code).find(|code| *code == system).unwrap_or("en")
}

#[cfg(test)]
mod tests {
    use stt_core::{AUTO, Engine};

    use super::*;

    #[test]
    fn speech_follows_the_system_language() {
        for (system, speech) in
            [("ru", "ru"), ("en", "en"), ("uk", "uk"), ("sk", "sk"), ("de", "en"), ("c", "en"), ("", "en")]
        {
            assert_eq!(speech_lang(system), speech, "{system}");
        }
    }

    #[test]
    fn every_language_of_speech_has_a_model() {
        let offered: Vec<_> = langs().map(|(code, _)| code).into_iter().filter(|code| *code != AUTO).collect();
        assert_eq!(offered, Engine::embedded(1).langs());
    }

    #[test]
    fn survives_round_trip_and_bad_files() {
        let path = std::env::temp_dir().join(format!("stt-settings-{}", std::process::id())).join("s.json");
        assert_eq!(Settings::load(&path), Settings::default());
        let s = Settings {
            lang: "uk".into(),
            paste: false,
            clipboard: false,
            trailing_space: true,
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

    #[test]
    fn relocates_once_and_never_overwrites() {
        let root = std::env::temp_dir().join(format!("stt-relocate-{}", std::process::id()));
        let (old, new) = (root.join("old/s.json"), root.join("new/s.json"));
        Settings::relocate(&old, &new).unwrap(); // nothing to move
        assert!(!new.exists());
        let first = Settings { hotkey: "Ctrl+Alt+1".into(), ..Settings::default() };
        first.save(&old).unwrap();
        Settings::relocate(&old, &new).unwrap();
        assert_eq!(Settings::load(&new), first);
        assert!(!old.parent().unwrap().exists());
        Settings { hotkey: "Ctrl+Alt+2".into(), ..Settings::default() }.save(&old).unwrap();
        Settings::relocate(&old, &new).unwrap();
        assert_eq!(Settings::load(&new), first);
        std::fs::remove_dir_all(root).unwrap();
    }
}
