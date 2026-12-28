//! X11. In a Wayland session the key press reaches only programs running through XWayland:
//! Wayland has no universal way to press keys in other programs' windows.

use anyhow::{Context, Result};
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{ConnectionExt as _, KEY_PRESS_EVENT, KEY_RELEASE_EVENT, KeyButMask, Window};
use x11rb::protocol::xtest::ConnectionExt as _;
use x11rb::rust_connection::RustConnection;

const CONTROL_L: u32 = 0xffe3;
const V: u32 = 0x76;

pub fn modifiers_held() -> Result<bool> {
    let (x, root) = connect()?;
    let held = KeyButMask::SHIFT | KeyButMask::CONTROL | KeyButMask::MOD1 | KeyButMask::MOD4;
    Ok(x.query_pointer(root)?.reply()?.mask.intersects(held))
}

pub fn press_ctrl_v() -> Result<()> {
    let (x, root) = connect()?;
    let (ctrl, v) = (keycode(&x, CONTROL_L)?, keycode(&x, V)?);
    for (kind, key) in
        [(KEY_PRESS_EVENT, ctrl), (KEY_PRESS_EVENT, v), (KEY_RELEASE_EVENT, v), (KEY_RELEASE_EVENT, ctrl)]
    {
        x.xtest_fake_input(kind, key, x11rb::CURRENT_TIME, root, 0, 0, 0)?.check()?;
    }
    Ok(())
}

fn connect() -> Result<(RustConnection, Window)> {
    let (x, screen) = x11rb::connect(None).context("нет доступа к X11, текст в буфере обмена")?;
    let root = x.setup().roots[screen].root;
    Ok((x, root))
}

/// The physical key with this symbol in any of the layouts: "V" is found even when the Russian layout is active.
fn keycode(x: &RustConnection, keysym: u32) -> Result<u8> {
    let (min, max) = (x.setup().min_keycode, x.setup().max_keycode);
    let map = x.get_keyboard_mapping(min, max - min + 1)?.reply()?;
    map.keysyms
        .chunks(map.keysyms_per_keycode as usize)
        .position(|syms| syms.contains(&keysym))
        .map(|i| min + i as u8)
        .context("в раскладках нет латинской V, текст в буфере обмена")
}
