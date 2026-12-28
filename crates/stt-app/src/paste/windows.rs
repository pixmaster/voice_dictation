use anyhow::{Result, bail};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput,
    VIRTUAL_KEY, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT, VK_V,
};

pub fn modifiers_held() -> Result<bool> {
    let held = |vk: VIRTUAL_KEY| unsafe { GetAsyncKeyState(vk.0 as i32) } < 0;
    Ok([VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN].into_iter().any(held))
}

/// Windows does not let such key presses through to programs running as administrator.
pub fn press_ctrl_v() -> Result<()> {
    #[cfg(feature = "fake-mic")]
    if let Ok(only) = std::env::var("STT_PASTE_HWND") {
        let front = unsafe { windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow() }.0 as usize;
        if only != front.to_string() {
            bail!("тест: в фокусе окно {front}, а не {only}");
        }
    }
    let up = KEYEVENTF_KEYUP;
    let none = KEYBD_EVENT_FLAGS(0);
    let keys = [key(VK_CONTROL, none), key(VK_V, none), key(VK_V, up), key(VK_CONTROL, up)];
    let sent = unsafe { SendInput(&keys, size_of::<INPUT>() as i32) };
    if sent as usize != keys.len() {
        bail!("Windows не пропустила вставку, текст в буфере обмена");
    }
    Ok(())
}

fn key(vk: VIRTUAL_KEY, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    let ki = KEYBDINPUT { wVk: vk, dwFlags: flags, ..Default::default() };
    INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki } }
}
