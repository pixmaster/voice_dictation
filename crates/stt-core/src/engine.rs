use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;
use std::thread;

use anyhow::{Context, Result, anyhow};
use flate2::read::GzDecoder;
use tinyasr::{Files, Models, Transcription, Word, lid};

use crate::embedded;
use crate::text::text;

/// Loaded models. Expensive to create, cheap to use: keep one for the whole run.
pub struct Engine {
    models: Models,
    lid: lid::Model,
}

impl Engine {
    /// The model built into the program.
    pub fn embedded(threads: usize) -> Result<Engine> {
        Engine::load_with(embedded::file, embedded::MODEL, threads)
    }

    /// `dir`: folder with tinyasr models (`*.gz`), `model`: name without the extension, for example `en-ru-uk`.
    pub fn load(dir: &Path, model: &str, threads: usize) -> Result<Engine> {
        let open = |name: &str| {
            let path = dir.join(name);
            File::open(&path).with_context(|| (text().cannot_open)(&path))
        };
        Engine::load_with(open, model, threads)
    }

    /// `open` provides the model files (`*.gz`) by name.
    fn load_with<R: Read>(open: impl Fn(&str) -> Result<R> + Sync, model: &str, threads: usize) -> Result<Engine> {
        let read = |name: &str| -> Result<Vec<u8>> {
            let mut out = Vec::new();
            GzDecoder::new(BufReader::new(open(name)?))
                .read_to_end(&mut out)
                .with_context(|| (text().model_damaged)(name))?;
            Ok(out)
        };
        let (asr, vad, lid, para) = thread::scope(|s| {
            let asr = s.spawn(|| read(&format!("{model}.tzf.gz")));
            let lid = s.spawn(|| read("tinylid.bin.gz"));
            let vad = read("silero_vad.onnx.gz");
            let para = read("tinypar.tpar.gz");
            (asr.join().unwrap(), vad, lid.join().unwrap(), para)
        });
        let vad = vad?;
        let files = Files { asr: &asr?, vad: &vad };
        let mut models = Models::load(files).map_err(|e| anyhow!((text().model_failed)(model, e)))?;
        models.set_para(Some(&para?)).map_err(|e| anyhow!("tinypar: {e}"))?;
        models.set_threads(threads);
        let mut lid = lid::Model::from_bytes(&lid?).map_err(|e| anyhow!("tinylid: {e}"))?;
        lid.set_vad(&vad).map_err(|e| anyhow!("tinylid: {e}"))?;
        lid.set_threads(threads);
        Ok(Engine { models, lid })
    }

    /// Languages of the loaded model.
    pub fn langs(&self) -> Vec<&str> {
        self.models.langs()
    }

    /// The spoken language, out of those the model knows, and the confidence. `None`: there is no speech.
    pub fn detect(&self, pcm: &[f32]) -> Option<(String, f32)> {
        self.lid.detect(pcm, &self.langs())
    }

    /// Recognizes a whole recording. `on_piece` receives finished pieces as they are transcribed.
    pub fn transcribe(
        &self,
        pcm: &[f32],
        lang: &str,
        beam: usize,
        mut on_piece: impl FnMut(&[Word]),
    ) -> Result<Vec<Word>> {
        let mut t = Transcription::new(&self.models, lang, beam).map_err(|e| anyhow!(e))?;
        t.push(pcm);
        t.finish();
        let mut words = Vec::new();
        for piece in t {
            on_piece(&piece);
            words.extend(piece);
        }
        Ok(words)
    }
}

/// Joins words into text: `join` means "no space before the word"; line breaks come as separate words.
pub fn join_words(words: &[Word]) -> String {
    let mut s = String::new();
    for w in words {
        if !(w.join || s.is_empty() || s.ends_with('\n')) {
            s.push(' ');
        }
        s.push_str(&w.text);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_model_loads() {
        let engine = Engine::embedded(4).unwrap();
        for lang in ["en", "ru", "uk"] {
            assert!(engine.langs().contains(&lang), "{lang}");
        }
    }

    #[test]
    fn words_are_joined_with_spaces_and_breaks() {
        let w = |text: &str, join| Word { text: text.into(), start: 0.0, end: 0.0, join };
        let ws = [w("Привет,", false), w("мир.", false), w("\n\n", true), w("Дальше", false), w("!", true)];
        assert_eq!(join_words(&ws), "Привет, мир.\n\nДальше!");
        assert_eq!(join_words(&[]), "");
    }
}
