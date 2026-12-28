//! While a combination is held, Windows repeats the key press. It intercepts the combination itself, but if Ctrl or
//! Alt is released slightly before the letter, the letter floods the active field. The hook swallows these repeats.

use std::sync::atomic::{AtomicBool, Ordering};

use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetMessageW, HC_ACTION, KBDLLHOOKSTRUCT, MSG, SetTimer, SetWindowsHookExW, UnhookWindowsHookEx,
    WH_KEYBOARD_LL, WM_KEYDOWN, WM_SYSKEYDOWN,
};

static ACTIVE: AtomicBool = AtomicBool::new(false);

pub fn block() {
    if !ACTIVE.swap(true, Ordering::SeqCst) {
        std::thread::spawn(|| {
            if let Err(e) = run() {
                eprintln!("key repeats are not intercepted: {e}");
            }
            ACTIVE.store(false, Ordering::SeqCst);
        });
    }
}

/// The hook removes itself within 100 ms: a new auto-repeat has no time to begin before that.
pub fn unblock() {
    ACTIVE.store(false, Ordering::SeqCst);
}

fn run() -> windows::core::Result<()> {
    unsafe {
        let hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(on_key), Some(GetModuleHandleW(None)?.into()), 0)?;
        // The thread must sleep in GetMessage, or the whole keyboard will lag. The timer wakes it to check the flag.
        SetTimer(None, 0, 100, None);
        let mut msg = MSG::default();
        while ACTIVE.load(Ordering::SeqCst) {
            if !GetMessageW(&mut msg, None, 0, 0).as_bool() {
                break;
            }
        }
        UnhookWindowsHookEx(hook)
    }
}

unsafe extern "system" fn on_key(code: i32, message: WPARAM, data: LPARAM) -> LRESULT {
    unsafe {
        if code == HC_ACTION as i32 && matches!(message.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN) {
            let key = &*(data.0 as *const KBDLLHOOKSTRUCT);
            // The state does not include this event yet: if the key is already down, this is a repeat.
            if GetAsyncKeyState(key.vkCode as i32) < 0 {
                return LRESULT(1);
            }
        }
        CallNextHookEx(None, code, message, data)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Installs a real hook for a split second: it lets first presses through, so it does not disturb anyone.
    #[test]
    fn hook_installs_and_removes_itself() {
        ACTIVE.store(true, Ordering::SeqCst);
        std::thread::spawn(|| {
            std::thread::sleep(std::time::Duration::from_millis(150));
            unblock();
        });
        run().unwrap();
        assert!(!ACTIVE.load(Ordering::SeqCst));
    }
}
