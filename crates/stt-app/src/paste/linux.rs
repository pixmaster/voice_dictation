//! X11. In a Wayland session the key press reaches only programs running through XWayland:
//! Wayland has no universal way to press keys in other programs' windows.

use std::thread::sleep;
use std::time::Duration;

use anyhow::{Context, Result, ensure};
use x11rb::connection::Connection;
use x11rb::protocol::xkb::{ConnectionExt as _, Group, ID};
use x11rb::protocol::xproto::{ConnectionExt as _, KEY_PRESS_EVENT, KEY_RELEASE_EVENT, KeyButMask, ModMask, Window};
use x11rb::protocol::xtest::ConnectionExt as _;
use x11rb::rust_connection::RustConnection;

use crate::text::text;

const CONTROL_L: u32 = 0xffe3;
const SHIFT_L: u32 = 0xffe1;
const V: u32 = 0x76;
/// A program looks up the symbol of a key when it gets to the key press, so the symbols must not change too early.
const KEEP_SYMBOLS: Duration = Duration::from_millis(300);

pub fn modifiers_held() -> Result<bool> {
    let (x, root) = connect()?;
    let held = KeyButMask::SHIFT | KeyButMask::CONTROL | KeyButMask::MOD1 | KeyButMask::MOD4;
    Ok(x.query_pointer(root)?.reply()?.mask.intersects(held))
}

pub fn press_ctrl_v() -> Result<()> {
    let (x, root) = connect()?;
    let (ctrl, v) = (keycode(&x, CONTROL_L)?, keycode(&x, V)?);
    press(&x, root, v, Some(ctrl))
}

/// Gives the characters to keys that have no symbol in the layout, and takes them back afterwards.
/// This way the text does not depend on the active layout.
pub fn type_text(said: &str) -> Result<()> {
    let (x, root) = connect()?;
    let free = free_keys(&x)?;
    ensure!(!free.is_empty(), text().no_free_keys);
    let caps_lock = x.query_pointer(root)?.reply()?.mask.contains(KeyButMask::LOCK);
    if caps_lock {
        set_caps_lock(&x, false)?;
    }
    let typed = type_with(&x, root, &free, said);
    for &key in &free {
        x.change_keyboard_mapping(1, key, 1, &[0])?.check()?;
    }
    if caps_lock {
        set_caps_lock(&x, true)?;
    }
    typed
}

fn type_with(x: &RustConnection, root: Window, free: &[u8], said: &str) -> Result<()> {
    let shift = keycode(x, SHIFT_L)?;
    let said: Vec<char> = said.chars().collect();
    let mut rest = &said[..];
    while !rest.is_empty() {
        // Each key takes two characters, the second one with Shift.
        let (set, count) = fitting(rest, free.len() * 2);
        for (&key, pair) in free.iter().zip(set.chunks(2)) {
            x.change_keyboard_mapping(1, key, 2, &[keysym(pair[0]), keysym(pair[pair.len() - 1])])?.check()?;
        }
        for c in &rest[..count] {
            let at = set.iter().position(|s| s == c).context("a character without a key")?;
            press(x, root, free[at / 2], (at % 2 == 1).then_some(shift))?;
        }
        sleep(KEEP_SYMBOLS);
        rest = &rest[count..];
    }
    Ok(())
}

/// The different characters at the start of the text, at most `max`, and how much of the text they cover.
fn fitting(said: &[char], max: usize) -> (Vec<char>, usize) {
    let mut set = Vec::new();
    for (i, &c) in said.iter().enumerate() {
        if !set.contains(&c) {
            if set.len() == max {
                return (set, i);
            }
            set.push(c);
        }
    }
    (set, said.len())
}

/// Latin-1 characters are their own symbols, the rest of Unicode is shifted.
fn keysym(c: char) -> u32 {
    match c as u32 {
        code @ 0x20..=0xff => code,
        code => 0x0100_0000 | code,
    }
}

fn press(x: &RustConnection, root: Window, key: u8, modifier: Option<u8>) -> Result<()> {
    let down = modifier.into_iter().chain([key]).map(|k| (KEY_PRESS_EVENT, k));
    let up = [key].into_iter().chain(modifier).map(|k| (KEY_RELEASE_EVENT, k));
    for (kind, key) in down.chain(up) {
        x.xtest_fake_input(kind, key, x11rb::CURRENT_TIME, root, 0, 0, 0)?.check()?;
    }
    Ok(())
}

/// With Caps Lock, programs turn the characters into capitals.
fn set_caps_lock(x: &RustConnection, on: bool) -> Result<()> {
    let (lock, none) = (ModMask::LOCK, ModMask::default());
    x.xkb_use_extension(1, 0)?.reply()?;
    let locks = if on { lock } else { none };
    x.xkb_latch_lock_state(ID::USE_CORE_KBD.into(), lock, locks, false, Group::M1, none, false, 0)?.check()?;
    Ok(())
}

fn connect() -> Result<(RustConnection, Window)> {
    let (x, screen) = x11rb::connect(None).context(text().no_x11)?;
    let root = x.setup().roots[screen].root;
    Ok((x, root))
}

/// The physical key with this symbol in any of the layouts: "V" is found even when the Russian layout is active.
fn keycode(x: &RustConnection, keysym: u32) -> Result<u8> {
    keys_where(x, |syms| syms.contains(&keysym))?.first().copied().context(text().no_latin_v)
}

fn free_keys(x: &RustConnection) -> Result<Vec<u8>> {
    keys_where(x, |syms| syms.iter().all(|s| *s == 0))
}

fn keys_where(x: &RustConnection, fits: impl Fn(&[u32]) -> bool) -> Result<Vec<u8>> {
    let (min, max) = (x.setup().min_keycode, x.setup().max_keycode);
    let map = x.get_keyboard_mapping(min, max - min + 1)?.reply()?;
    let keys = (min..=max).zip(map.keysyms.chunks(map.keysyms_per_keycode as usize));
    Ok(keys.filter(|(_, syms)| fits(syms)).map(|(key, _)| key).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_as_much_text_as_the_keys_can_hold() {
        let said: Vec<char> = "abba cab".chars().collect();
        assert_eq!(fitting(&said, 36), (vec!['a', 'b', ' ', 'c'], 8));
        assert_eq!(fitting(&said, 3), (vec!['a', 'b', ' '], 5));
        assert_eq!(fitting(&said, 1), (vec!['a'], 1));
    }

    #[test]
    fn symbols_of_characters() {
        assert_eq!(
            ['a', ' ', 'é', 'Ж', 'ž', '…'].map(keysym),
            [0x61, 0x20, 0xe9, 0x0100_0416, 0x0100_017e, 0x0100_2026]
        );
    }
}
