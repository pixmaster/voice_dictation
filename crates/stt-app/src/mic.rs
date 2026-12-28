//! Recording from the selected microphone.

use std::sync::mpsc::{Receiver, Sender, channel};

use anyhow::{Context, Result, bail};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, FromSample, SampleFormat, SizedSample, Stream, StreamConfig, SupportedStreamConfig};
use serde::{Deserialize, Serialize};
use stt_core::audio::downmix;

/// A microphone in the settings. The name is stored so that it can be shown even when the device is disconnected.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Microphone {
    pub id: String,
    pub name: String,
}

/// Connected microphones.
pub fn list() -> Vec<Microphone> {
    let devices = cpal::default_host().input_devices().into_iter().flatten();
    devices
        .filter_map(|d| {
            let (id, name) = (d.id().ok()?.to_string(), d.description().ok()?.name().to_string());
            Some(Microphone { id, name })
        })
        .collect()
}

/// A recording in progress. The microphone is released when the value is dropped.
pub struct Mic {
    _stream: Option<Stream>,
    chunks: Receiver<Result<Vec<f32>, String>>,
    pub rate: u32,
}

impl Mic {
    /// `selected`: the microphone from the settings, `None`: the system default.
    pub fn start(selected: Option<&Microphone>) -> Result<Mic> {
        #[cfg(feature = "fake-mic")]
        if let Some(path) = std::env::var_os("STT_FAKE_MIC") {
            let (tx, chunks) = channel();
            tx.send(Ok(stt_core::audio::load(path.as_ref())?))?;
            std::mem::forget(tx); // the channel stays open, as with a real microphone
            return Ok(Mic { _stream: None, chunks, rate: stt_core::SAMPLE_RATE });
        }
        let (device, config) = input(selected)?;
        let (tx, chunks) = channel();
        let rate = config.sample_rate();
        let stream = match config.sample_format() {
            SampleFormat::F32 => open::<f32>(&device, config.into(), tx),
            SampleFormat::I16 => open::<i16>(&device, config.into(), tx),
            SampleFormat::I32 => open::<i32>(&device, config.into(), tx),
            other => bail!("формат микрофона не поддерживается: {other}"),
        }
        .context("не удалось открыть микрофон")?;
        stream.play().context("не удалось начать запись")?;
        Ok(Mic { _stream: Some(stream), chunks, rate })
    }

    /// Takes the accumulated sound (mono). An error means the microphone was disconnected.
    pub fn drain(&self, out: &mut Vec<f32>) -> Result<(), String> {
        for chunk in self.chunks.try_iter() {
            out.extend(chunk?);
        }
        Ok(())
    }
}

fn input(selected: Option<&Microphone>) -> Result<(Device, SupportedStreamConfig)> {
    let host = cpal::default_host();
    let device = match selected {
        Some(m) => {
            m.id.parse()
                .ok()
                .and_then(|id| host.device_by_id(&id))
                .with_context(|| format!("микрофон «{}» не подключён, выберите другой в настройках", m.name))?
        }
        None => host.default_input_device().context("микрофон не найден")?,
    };
    let config = device.default_input_config().context("микрофон недоступен, проверьте разрешения в системе")?;
    Ok((device, config))
}

fn open<T>(device: &Device, config: StreamConfig, tx: Sender<Result<Vec<f32>, String>>) -> Result<Stream, cpal::Error>
where
    T: SizedSample,
    f32: FromSample<T>,
{
    let channels = config.channels as usize;
    let errors = tx.clone();
    device.build_input_stream(
        config,
        move |data: &[T], _: &_| {
            let samples: Vec<f32> = data.iter().map(|&s| s.to_sample()).collect();
            let mut mono = Vec::with_capacity(samples.len() / channels);
            downmix(&samples, channels, &mut mono);
            let _ = tx.send(Ok(mono));
        },
        move |e| {
            use cpal::ErrorKind::*;
            // A skipped buffer or a changed recording priority does no harm.
            if !matches!(e.kind(), Xrun | RealtimeDenied | DeviceChanged) {
                let _ = errors.send(Err(e.to_string()));
            }
        },
        None,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Only reads device settings, does not start recording.
    #[test]
    #[ignore = "нужен микрофон"]
    fn every_listed_microphone_can_be_selected() {
        let mics = list();
        assert!(!mics.is_empty());
        for m in std::iter::once(None).chain(mics.iter().map(Some)) {
            let (_, c) = input(m).unwrap();
            let name = m.map_or("(основной)", |m| &m.name);
            println!("{name}: {} Гц, {} кан., {}", c.sample_rate(), c.channels(), c.sample_format());
            assert!(matches!(c.sample_format(), SampleFormat::F32 | SampleFormat::I16 | SampleFormat::I32));
        }
    }

    #[test]
    fn missing_microphone_is_named_in_the_error() {
        for id in ["wasapi:{0.0.1.00000000}.{нет}", "мусор", ""] {
            let gone = Microphone { id: id.into(), name: "Гарнитура".into() };
            let e = input(Some(&gone)).err().unwrap().to_string();
            assert!(e.contains("«Гарнитура» не подключён"), "{e}");
        }
    }
}
