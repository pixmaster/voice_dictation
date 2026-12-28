//! Recognition core: sound from a file or microphone -> text. Shared by the command line, the widget and Android.

pub mod audio;
mod embedded;
mod engine;
pub mod i18n;
mod text;

pub use embedded::MODEL as EMBEDDED_MODEL;
pub use engine::{Engine, join_words};
pub use tinyasr::{DEFAULT_BEAM, SAMPLE_RATE, Word};
