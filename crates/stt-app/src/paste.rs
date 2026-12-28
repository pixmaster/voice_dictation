//! Inserting text into the window that has input focus.

use std::sync::Mutex;
use std::thread::sleep;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};

use crate::text::text;

#[cfg_attr(windows, path = "paste/windows.rs")]
#[cfg_attr(target_os = "linux", path = "paste/linux.rs")]
mod keys;

pub fn to_clipboard(said: &str) -> Result<()> {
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
pub fn ctrl_v() -> Result<()> {
    // Gives programs that watch the clipboard time to release it.
    sleep(Duration::from_millis(30));
    wait_for_modifiers()?;
    keys::press_ctrl_v()
}

/// Waits until the keys are released: after the hotkey, Ctrl and Alt are often still down,
/// and Ctrl+V would turn into Ctrl+Alt+V.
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
