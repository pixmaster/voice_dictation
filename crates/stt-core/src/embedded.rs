//! The models inside the program itself, so that it works from any folder and on any computer.

use anyhow::{Result, bail};

/// Name of the recognition model that is built in.
pub const MODEL: &str = "en-ru-uk";

macro_rules! model {
    ($name:literal) => {
        include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../tinyasr/models/", $name)).as_slice()
    };
}

pub fn file(name: &str) -> Result<&'static [u8]> {
    Ok(match name {
        "en-ru-uk.tzf.gz" => model!("en-ru-uk.tzf.gz"),
        "silero_vad.onnx.gz" => model!("silero_vad.onnx.gz"),
        "tinylid.bin.gz" => model!("tinylid.bin.gz"),
        "tinypar.tpar.gz" => model!("tinypar.tpar.gz"),
        _ => bail!("no built-in model {name}"),
    })
}
