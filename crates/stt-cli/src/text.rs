//! Help and messages. Each language has its own file; a missing translation does not compile.

mod en;
mod ru;
mod sk;

use stt_core::i18n::{self, Lang};

pub struct Text {
    // --help
    pub about: &'static str,
    pub files: &'static str,
    pub lang: &'static str,
    pub model: &'static str,
    pub models_dir: &'static str,
    pub threads: &'static str,
    pub beam: &'static str,
    pub words: &'static str,
    // messages
    pub loaded: fn(ms: f64) -> String,
    pub failed: fn(files: usize) -> String,
    pub no_speech: &'static str,
    pub detected: fn(lang: &str, percent: f32) -> String,
    pub timing: fn(&Timing) -> String,
}

/// Length of the sound in seconds and what was spent on it in milliseconds.
pub struct Timing {
    pub sound: f64,
    pub read: f64,
    pub detect: f64,
    pub recognize: f64,
}

impl Timing {
    /// How many times faster than real time the recognition was.
    fn speed(&self) -> f64 {
        self.sound * 1000.0 / self.recognize
    }
}

pub fn text() -> &'static Text {
    match i18n::current() {
        Lang::En => &en::TEXT,
        Lang::Ru => &ru::TEXT,
        Lang::Sk => &sk::TEXT,
    }
}
