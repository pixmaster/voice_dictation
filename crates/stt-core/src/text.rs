//! Error messages of the core. Each language has its own file; a missing translation does not compile.

mod en;
mod ru;
mod sk;

use std::path::Path;

use crate::i18n::{self, Lang};

pub struct Text {
    pub cannot_open: fn(&Path) -> String,
    pub unknown_format: fn(&Path) -> String,
    pub no_track: &'static str,
    pub no_codec_params: &'static str,
    pub unknown_codec: &'static str,
    pub read_failed: &'static str,
    pub rate_changes: &'static str,
    pub decode_failed: &'static str,
    pub no_sound: fn(&Path) -> String,
    pub model_damaged: fn(file: &str) -> String,
    pub model_failed: fn(model: &str, error: &str) -> String,
    pub unknown_lang: fn(lang: &str, known: &str) -> String,
}

pub fn text() -> &'static Text {
    match i18n::current() {
        Lang::En => &en::TEXT,
        Lang::Ru => &ru::TEXT,
        Lang::Sk => &sk::TEXT,
    }
}
