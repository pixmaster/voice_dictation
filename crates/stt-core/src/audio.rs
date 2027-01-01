//! Converts any sound to what tinyasr accepts: mono, 16 kHz, f32 in [-1, 1].

use std::fs::File;
use std::path::Path;

use anyhow::{Context, Result, bail};
use rubato::audioadapter_buffers::direct::InterleavedSlice;
use rubato::{Fft, FixedSync, Resampler};
use symphonia::core::codecs::audio::AudioDecoderOptions;
use symphonia::core::codecs::registry::CodecRegistry;
use symphonia::core::errors::Error;
use symphonia::core::formats::TrackType;
use symphonia::core::formats::probe::Hint;
use symphonia::core::io::MediaSourceStream;
use symphonia_opus::OpusDecoder;

use crate::SAMPLE_RATE;
use crate::text::text;

/// Reads a whole audio file (wav, mp3, m4a/mp4, flac, ogg/opus, mkv/webm).
pub fn load(path: &Path) -> Result<Vec<f32>> {
    let file = File::open(path).with_context(|| (text().cannot_open)(path))?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }
    let mut format = symphonia::default::get_probe()
        .probe(&hint, mss, Default::default(), Default::default())
        .with_context(|| (text().unknown_format)(path))?;
    let track = format.default_track(TrackType::Audio).context(text().no_track)?;
    let track_id = track.id;
    let params = track.codec_params.as_ref().and_then(|p| p.audio()).context(text().no_codec_params)?;
    let mut decoder =
        codecs().make_audio_decoder(params, &AudioDecoderOptions::default()).context(text().unknown_codec)?;

    let (mut mono, mut rate, mut buf) = (Vec::new(), 0, Vec::<f32>::new());
    while let Some(packet) = format.next_packet().context(text().read_failed)? {
        if packet.track_id != track_id {
            continue;
        }
        match decoder.decode(&packet) {
            Ok(audio) => {
                let spec = audio.spec();
                if rate != 0 && rate != spec.rate() {
                    bail!(text().rate_changes);
                }
                rate = spec.rate();
                let channels = spec.channels().count();
                audio.copy_to_vec_interleaved(&mut buf);
                downmix(&buf, channels, &mut mono);
            }
            Err(Error::DecodeError(_)) => {} // damaged packet: skip it and read the rest
            Err(e) => return Err(e).context(text().decode_failed),
        }
    }
    if mono.is_empty() {
        bail!((text().no_sound)(path));
    }
    to_16k(mono, rate)
}

/// The decoders of symphonia and Opus, which symphonia itself does not have: messengers and browsers record in it.
fn codecs() -> CodecRegistry {
    let mut codecs = CodecRegistry::new();
    symphonia::default::register_enabled_codecs(&mut codecs);
    codecs.register_audio_decoder::<OpusDecoder>();
    codecs
}

/// Appends the average of the channels to `out`.
pub fn downmix(interleaved: &[f32], channels: usize, out: &mut Vec<f32>) {
    let k = 1.0 / channels as f32;
    out.extend(interleaved.chunks_exact(channels).map(|f| f.iter().sum::<f32>() * k));
}

/// Resamples a whole mono signal to 16 kHz.
pub fn to_16k(mono: Vec<f32>, rate: u32) -> Result<Vec<f32>> {
    if rate == SAMPLE_RATE || mono.is_empty() {
        return Ok(mono);
    }
    let n = mono.len();
    let input = InterleavedSlice::new(&mono, 1, n)?;
    let mut fft = Fft::<f32>::new(rate as usize, SAMPLE_RATE as usize, 1024, 1, FixedSync::Both)?;
    Ok(fft.process_all(&input, n, None)?.take_data())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stereo_is_averaged() {
        let mut out = Vec::new();
        downmix(&[1.0, 0.0, -0.5, 0.5], 2, &mut out);
        assert_eq!(out, [0.5, 0.0]);
    }

    /// Opus in ogg, as messengers record it. The file is a second of a 440 Hz tone at half level, encoded with opus-pure.
    #[test]
    fn reads_opus() {
        let got = load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata/tone_opus.ogg")).unwrap();
        let rate = SAMPLE_RATE as usize;
        assert!(got.len().abs_diff(rate) <= rate / 50, "{}", got.len());
        let middle = &got[rate / 10..rate * 9 / 10]; // a whole number of periods
        let (mut sin, mut cos) = (0.0, 0.0);
        for (i, x) in middle.iter().enumerate() {
            let phase = std::f64::consts::TAU * 440.0 * i as f64 / rate as f64;
            sin += f64::from(*x) * phase.sin();
            cos += f64::from(*x) * phase.cos();
        }
        let level = 2.0 * sin.hypot(cos) / middle.len() as f64;
        assert!((level - 0.5).abs() < 0.02, "{level}");
    }

    /// After resampling, a 440 Hz tone is still a 440 Hz tone of the same loudness and length.
    #[test]
    fn resampling_keeps_length_pitch_and_level() {
        for rate in [44_100u32, 48_000, 8_000] {
            let tone = |r: u32| -> Vec<f32> {
                (0..r).map(|i| 0.5 * (std::f32::consts::TAU * 440.0 * i as f32 / r as f32).sin()).collect()
            };
            let (got, want) = (to_16k(tone(rate), rate).unwrap(), tone(SAMPLE_RATE));
            assert!(got.len().abs_diff(want.len()) <= 1, "{rate}: {}", got.len());
            let worst = got[1000..15000].iter().zip(&want[1000..15000]).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
            assert!(worst < 0.02, "{rate}: off by {worst}");
        }
    }
}
