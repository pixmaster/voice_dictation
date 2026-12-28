//! Worker thread: records on request, recognizes speech, delivers the text.

use std::sync::Mutex;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use serde::Serialize;
use stt_core::{AUTO, DEFAULT_BEAM, Engine, audio, join_words};
use tauri::{AppHandle, Emitter, Manager};

use crate::mic::Mic;
use crate::text::text;
use crate::{paste, prefs};

const THREADS: usize = 4;
/// A forgotten recording ends by itself and is recognized.
const MAX_RECORDING: Duration = Duration::from_secs(10 * 60);

/// What the button and the hotkey ask for.
#[derive(Clone, Copy, PartialEq)]
pub enum Command {
    /// Start recording, or finish it if it is already running.
    Toggle,
    Start,
    Stop,
}

#[derive(Clone, Serialize)]
pub struct State {
    kind: &'static str,
    message: String,
}

impl State {
    pub const LOADING: State = State { kind: "loading", message: String::new() };
}

pub fn run(app: AppHandle, commands: Receiver<Command>) {
    let engine = Engine::embedded(THREADS);
    if let Err(e) = engine.prepare(&prefs::current(&app).lang) {
        return set_state(&app, "error", format!("{e:#}"));
    }
    set_state(&app, "idle", "");
    let mut held = None;
    while let Some(command) = held.take().or_else(|| commands.recv().ok()) {
        if command == Command::Stop {
            continue; // the recording has already ended by itself, for example because of an error
        }
        match dictate(&app, &engine, &commands) {
            Ok(()) => set_state(&app, "done", ""),
            Err(e) => set_state(&app, "error", format!("{e:#}")),
        }
        // Presses during recognition do not start a new recording, except for a combination that is still held.
        held = commands.try_iter().last().filter(|c| *c == Command::Start);
    }
}

fn dictate(app: &AppHandle, engine: &Engine, commands: &Receiver<Command>) -> Result<()> {
    let (pcm, rate) = thread::scope(|s| {
        // After a change of the language its model has time to load while the person is speaking.
        s.spawn(|| engine.prepare(&prefs::current(app).lang));
        record(app, commands)
    })?;
    set_state(app, "processing", "");
    let settings = prefs::current(app);
    let pcm = audio::to_16k(pcm, rate)?;
    let lang = match settings.lang.as_str() {
        AUTO => engine.detect(&pcm)?.context(text().no_speech)?.0,
        lang => lang.to_string(),
    };
    let said = join_words(&engine.transcribe(&pcm, &lang, DEFAULT_BEAM, |_| {})?);
    if said.trim().is_empty() {
        bail!(text().no_speech);
    }
    paste::to_clipboard(&said)?;
    if settings.paste {
        paste::ctrl_v()?;
    }
    Ok(())
}

/// Records until told to finish. If the microphone is disconnected, returns what has been recorded so far.
fn record(app: &AppHandle, commands: &Receiver<Command>) -> Result<(Vec<f32>, u32)> {
    let mic = Mic::start(prefs::current(app).mic.as_ref())?;
    let (started, mut pcm) = (Instant::now(), Vec::new());
    set_state(app, "recording", "");
    loop {
        let command = commands.recv_timeout(Duration::from_millis(50));
        let before = pcm.len();
        let lost = mic.drain(&mut pcm);
        let _ = app.emit("level", level(&pcm[before..]));
        match (command, lost) {
            (_, Err(e)) if pcm.is_empty() => bail!((text().mic_lost)(&e)),
            (Err(RecvTimeoutError::Timeout) | Ok(Command::Start), Ok(())) if started.elapsed() < MAX_RECORDING => {}
            _ => return Ok((pcm, mic.rate)),
        }
    }
}

/// Loudness of a piece of sound, 0..1: from silence (-50 dB) to loud speech (-10 dB).
fn level(pcm: &[f32]) -> f32 {
    if pcm.is_empty() {
        return 0.0;
    }
    let rms = (pcm.iter().map(|x| x * x).sum::<f32>() / pcm.len() as f32).sqrt();
    ((20.0 * rms.max(1e-6).log10() + 50.0) / 40.0).clamp(0.0, 1.0)
}

fn set_state(app: &AppHandle, kind: &'static str, message: impl Into<String>) {
    let state = State { kind, message: message.into() };
    *app.state::<Mutex<State>>().lock().unwrap() = state.clone();
    let _ = app.emit("state", state);
}

#[cfg(test)]
mod tests {
    use super::level;

    #[test]
    fn level_spans_silence_to_loud_speech() {
        assert_eq!(level(&[]), 0.0);
        assert_eq!(level(&[0.0; 100]), 0.0);
        assert_eq!(level(&[0.5; 100]), 1.0);
        assert!((0.4..0.6).contains(&level(&[0.0316; 100]))); // -30 dB
    }
}
