use std::thread::sleep;
use std::time::Duration;

use anyhow::{Result, bail};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_KEYUP,
    KEYEVENTF_UNICODE, SendInput, VIRTUAL_KEY, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT, VK_V,
};

use crate::text::text;

pub fn modifiers_held() -> Result<bool> {
    let held = |vk: VIRTUAL_KEY| unsafe { GetAsyncKeyState(vk.0 as i32) } < 0;
    Ok([VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN].into_iter().any(held))
}

pub fn press_ctrl_v() -> Result<()> {
    let up = KEYEVENTF_KEYUP;
    let none = KEYBD_EVENT_FLAGS(0);
    send(&[key(VK_CONTROL, none), key(VK_V, none), key(VK_V, up), key(VK_CONTROL, up)])
}

/// Sends characters instead of keys, so neither the keyboard layout nor Caps Lock matters.
pub fn type_text(said: &str) -> Result<()> {
    let units: Vec<u16> = said.encode_utf16().collect();
    for part in units.chunks(100) {
        send(&part.iter().flat_map(|&unit| character(unit)).collect::<Vec<_>>())?;
        sleep(Duration::from_millis(10)); // a slow program has time to keep up with a long text
    }
    Ok(())
}

/// Windows does not let such key presses through to programs running as administrator, and does not report it.
fn send(keys: &[INPUT]) -> Result<()> {
    #[cfg(feature = "fake-mic")]
    if let Ok(only) = std::env::var("STT_PASTE_HWND") {
        let front = unsafe { windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow() }.0 as usize;
        if only != front.to_string() {
            bail!("test: window {front} has focus, not {only}");
        }
    }
    let sent = unsafe { SendInput(keys, size_of::<INPUT>() as i32) };
    if sent as usize != keys.len() {
        bail!(text().paste_blocked);
    }
    Ok(())
}

fn key(vk: VIRTUAL_KEY, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    input(KEYBDINPUT { wVk: vk, dwFlags: flags, ..Default::default() })
}

/// Press and release of a UTF-16 unit.
fn character(unit: u16) -> [INPUT; 2] {
    [KEYEVENTF_UNICODE, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP]
        .map(|flags| input(KEYBDINPUT { wScan: unit, dwFlags: flags, ..Default::default() }))
}

fn input(ki: KEYBDINPUT) -> INPUT {
    INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki } }
}
