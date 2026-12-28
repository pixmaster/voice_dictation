//! Converts any sound to what tinyasr accepts: mono, 16 kHz, f32 in [-1, 1].

use std::fs::File;
use std::path::Path;

use anyhow::{Context, Result, bail};
use rubato::audioadapter_buffers::direct::InterleavedSlice;
use rubato::{Fft, FixedSync, Resampler};
use symphonia::core::codecs::audio::AudioDecoderOptions;
use symphonia::core::errors::Error;
use symphonia::core::formats::TrackType;
use symphonia::core::formats::probe::Hint;
use symphonia::core::io::MediaSourceStream;

use crate::SAMPLE_RATE;

/// Reads a whole audio file (wav, mp3, m4a/mp4, flac, ogg, mkv/webm).
pub fn load(path: &Path) -> Result<Vec<f32>> {
    let file = File::open(path).with_context(|| format!("не удалось открыть {}", path.display()))?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }
    let mut format = symphonia::default::get_probe()
        .probe(&hint, mss, Default::default(), Default::default())
        .with_context(|| format!("неизвестный формат: {}", path.display()))?;
    let track = format.default_track(TrackType::Audio).context("в файле нет звуковой дорожки")?;
    let track_id = track.id;
    let params = track.codec_params.as_ref().and_then(|p| p.audio()).context("нет параметров кодека")?;
    let mut decoder = symphonia::default::get_codecs()
        .make_audio_decoder(params, &AudioDecoderOptions::default())
        .context("кодек не поддерживается")?;

    let (mut mono, mut rate, mut buf) = (Vec::new(), 0, Vec::<f32>::new());
    while let Some(packet) = format.next_packet().context("ошибка чтения файла")? {
        if packet.track_id != track_id {
            continue;
        }
        match decoder.decode(&packet) {
            Ok(audio) => {
                let spec = audio.spec();
                if rate != 0 && rate != spec.rate() {
                    bail!("частота дискретизации меняется посреди файла");
                }
                rate = spec.rate();
                let channels = spec.channels().count();
                audio.copy_to_vec_interleaved(&mut buf);
                downmix(&buf, channels, &mut mono);
            }
            Err(Error::DecodeError(_)) => {} // damaged packet: skip it and read the rest
            Err(e) => return Err(e).context("ошибка декодирования"),
        }
    }
    if mono.is_empty() {
        bail!("в файле нет звука: {}", path.display());
    }
    to_16k(mono, rate)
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
            assert!(worst < 0.02, "{rate}: расхождение {worst}");
        }
    }
}
