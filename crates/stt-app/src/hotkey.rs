//! Global hotkey: records from any program, either on a press or while it is held.

use std::sync::mpsc::Sender;

use tauri::plugin::TauriPlugin;
use tauri::{AppHandle, Manager, Wry};
use tauri_plugin_global_shortcut::{Builder, Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

use crate::dictation::Command;
use crate::prefs;

#[cfg(windows)]
mod repeats;

pub fn plugin() -> TauriPlugin<Wry> {
    Builder::new()
        .with_handler(|app, _, event| {
            let command = match (event.state, prefs::current(app).hotkey_hold) {
                (ShortcutState::Pressed, false) => Command::Toggle,
                (ShortcutState::Pressed, true) => Command::Start,
                (ShortcutState::Released, true) => Command::Stop,
                (ShortcutState::Released, false) => return,
            };
            #[cfg(windows)]
            match command {
                Command::Start => repeats::block(),
                _ => repeats::unblock(),
            }
            let _ = app.state::<Sender<Command>>().send(command);
        })
        .build()
}

/// Enables a combination in place of the previous one. An empty string only disables the previous one.
pub fn set(app: &AppHandle, keys: &str) -> Result<(), String> {
    let shortcut = if keys.is_empty() { None } else { Some(parse(keys)?) };
    let manager = app.global_shortcut();
    #[cfg(windows)]
    repeats::unblock(); // the release of a removed combination will never be reported
    manager.unregister_all().map_err(|e| e.to_string())?;
    match shortcut {
        Some(s) => manager.register(s).map_err(|_| format!("{keys} занято другой программой")),
        None => Ok(()),
    }
}

pub fn is_active(app: &AppHandle, keys: &str) -> bool {
    parse(keys).is_ok_and(|s| app.global_shortcut().is_registered(s))
}

/// Parses a combination and rejects those that would break normal typing.
fn parse(keys: &str) -> Result<Shortcut, String> {
    let s: Shortcut = keys.parse().map_err(|_| format!("клавиша не поддерживается: {keys}"))?;
    let function_key = matches!(s.key.to_string().strip_prefix('F').map(str::parse::<u8>), Some(Ok(_)));
    if !function_key && !s.mods.intersects(Modifiers::CONTROL | Modifiers::ALT | Modifiers::SUPER) {
        return Err("добавьте Ctrl, Alt или Win, иначе клавиша перестанет печатать".into());
    }
    if s.mods == Modifiers::CONTROL && s.key == Code::KeyV {
        return Err("Ctrl+V нужно самой программе для вставки текста".into());
    }
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn accepts_only_safe_combinations() {
        for ok in ["Ctrl+Alt+D", "Ctrl+Shift+Space", "Super+Alt+1", "F9", "Shift+F9", "Ctrl+Alt+V", "Ctrl+Backquote"] {
            assert!(parse(ok).is_ok(), "{ok}: {:?}", parse(ok));
        }
        for bad in ["", "D", "Shift+D", "Space", "Ctrl+V", "Ctrl+Alt", "Ctrl+Nope"] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }
}
