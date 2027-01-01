//! Handing the text over: into the window that has input focus, through the clipboard or past it.

use std::sync::Mutex;
use std::thread::sleep;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};

use crate::settings::Settings;
use crate::text::text;

#[cfg_attr(windows, path = "paste/windows.rs")]
#[cfg_attr(target_os = "linux", path = "paste/linux.rs")]
mod keys;

/// Inserts or copies the recognized text, as the settings say.
pub fn deliver(said: &str, settings: &Settings) -> Result<()> {
    let end = if settings.trailing_space { " " } else { "" };
    let whole = format!("{}{end}", said.trim());
    if settings.paste && !settings.clipboard {
        let typed = type_text(&format!("{}{end}", one_line(said)));
        if typed.is_err() {
            to_clipboard(&whole)?; // otherwise what was said would be lost
        }
        return typed;
    }
    to_clipboard(&whole)?;
    if settings.paste {
        ctrl_v()?;
    }
    Ok(())
}

/// The model splits long speech into paragraphs. A typed line break is the Enter key, which sends the message in a chat.
fn one_line(said: &str) -> String {
    said.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn to_clipboard(said: &str) -> Result<()> {
    // On Linux the program itself serves the text while the object is alive, so there is one for the whole run.
    static CLIPBOARD: Mutex<Option<arboard::Clipboard>> = Mutex::new(None);
    let mut clipboard = CLIPBOARD.lock().unwrap();
    if clipboard.is_none() {
        *clipboard = Some(arboard::Clipboard::new().context(text().clipboard_unavailable)?);
    }
    let clipboard = clipboard.as_mut().context(text().clipboard_unavailable)?;
    clipboard.set_text(said).context(text().clipboard_busy)
}

/// Presses Ctrl+V for the user. The button window does not take focus, so the user's program gets the key press.
fn ctrl_v() -> Result<()> {
    // Gives programs that watch the clipboard time to release it.
    sleep(Duration::from_millis(30));
    wait_for_modifiers()?;
    keys::press_ctrl_v()
}

/// Types the text for the user, past the clipboard.
fn type_text(said: &str) -> Result<()> {
    wait_for_modifiers()?;
    keys::type_text(said)
}

/// Waits until the keys are released: after the hotkey, Ctrl and Alt are often still down,
/// and Ctrl+V would turn into Ctrl+Alt+V, and typed letters into commands.
fn wait_for_modifiers() -> Result<()> {
    let started = Instant::now();
    while keys::modifiers_held()? {
        if started.elapsed() > Duration::from_secs(3) {
            bail!(text().keys_held);
        }
        sleep(Duration::from_millis(10));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::one_line;

    #[test]
    fn typed_text_has_no_line_breaks() {
        assert_eq!(one_line("First paragraph.\n\nSecond one.\nThird."), "First paragraph. Second one. Third.");
    }
}
