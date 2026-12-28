use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;
use std::sync::{Mutex, OnceLock};
use std::thread;

use anyhow::{Context, Result, anyhow};
use flate2::read::GzDecoder;
use tinyasr::{Files, Models, Transcription, Word, lid};

use crate::embedded;
use crate::text::text;

/// Language value meaning "detect from the recording".
pub const AUTO: &str = "auto";

/// Provides the model files (`*.gz`) by name.
type Open = Box<dyn Fn(&str) -> Result<Box<dyn Read>> + Send + Sync>;

/// Recognition models. Each one is loaded on first use and then stays in memory: keep one engine for the whole run.
pub struct Engine {
    open: Open,
    threads: usize,
    recognizers: Vec<Recognizer>,
    lid: Lazy<lid::Model>,
}

/// One recognition model and the languages it is used for.
struct Recognizer {
    model: String,
    langs: Vec<String>,
    loaded: Lazy<Models>,
}

impl Engine {
    /// The models built into the program.
    pub fn embedded(threads: usize) -> Engine {
        let recognizers = embedded::MODELS.map(|(model, langs)| Recognizer {
            model: model.into(),
            langs: langs.iter().map(|l| l.to_string()).collect(),
            loaded: Lazy::default(),
        });
        let open: Open = Box::new(|name| Ok(Box::new(embedded::file(name)?)));
        Engine { open, threads, recognizers: recognizers.into(), lid: Lazy::default() }
    }

    /// `dir`: folder with tinyasr models (`*.gz`), `model`: name without the extension, for example `en-ru-uk`.
    pub fn load(dir: &Path, model: &str, threads: usize) -> Result<Engine> {
        let dir = dir.to_owned();
        let open: Open = Box::new(move |name| {
            let path = dir.join(name);
            Ok(Box::new(File::open(&path).with_context(|| (text().cannot_open)(&path))?))
        });
        let mut engine = Engine { open, threads, recognizers: Vec::new(), lid: Lazy::default() };
        let loaded = engine.load_recognizer(model)?;
        let langs = loaded.langs().into_iter().map(String::from).collect();
        engine.recognizers.push(Recognizer { model: model.into(), langs, loaded: loaded.into() });
        Ok(engine)
    }

    /// Languages of speech.
    pub fn langs(&self) -> Vec<&str> {
        self.recognizers.iter().flat_map(|r| &r.langs).map(String::as_str).collect()
    }

    /// Loads in advance what recognition in this language needs. For [`AUTO`] the model with the most languages is
    /// loaded; another one, if the speech turns out to need it, is loaded later.
    pub fn prepare(&self, lang: &str) -> Result<()> {
        if lang == AUTO {
            self.lid()?;
            self.recognizer(self.langs()[0])?;
        } else {
            self.recognizer(lang)?;
        }
        Ok(())
    }

    /// The spoken language, out of [`Engine::langs`], and the confidence. `None`: there is no speech.
    pub fn detect(&self, pcm: &[f32]) -> Result<Option<(String, f32)>> {
        Ok(self.lid()?.detect(pcm, &self.langs()))
    }

    /// Recognizes a whole recording. `on_piece` receives finished pieces as they are transcribed.
    pub fn transcribe(
        &self,
        pcm: &[f32],
        lang: &str,
        beam: usize,
        mut on_piece: impl FnMut(&[Word]),
    ) -> Result<Vec<Word>> {
        let mut t = Transcription::new(self.recognizer(lang)?, lang, beam).map_err(|e| anyhow!(e))?;
        t.push(pcm);
        t.finish();
        let mut words = Vec::new();
        for piece in t {
            on_piece(&piece);
            words.extend(piece);
        }
        Ok(words)
    }

    /// The model for the language, loaded if necessary.
    fn recognizer(&self, lang: &str) -> Result<&Models> {
        let knows = |r: &&Recognizer| r.langs.iter().any(|l| l.eq_ignore_ascii_case(lang));
        let found = self.recognizers.iter().find(knows);
        let found = found.with_context(|| (text().unknown_lang)(lang, &self.langs().join(", ")))?;
        found.loaded.get(|| self.load_recognizer(&found.model))
    }

    fn load_recognizer(&self, model: &str) -> Result<Models> {
        let (asr, vad, para) = thread::scope(|s| {
            let asr = s.spawn(|| self.read(&format!("{model}.tzf.gz")));
            let (vad, para) = (self.read("silero_vad.onnx.gz"), self.read("tinypar.tpar.gz"));
            (asr.join().unwrap(), vad, para)
        });
        let files = Files { asr: &asr?, vad: &vad? };
        let mut models = Models::load(files).map_err(|e| anyhow!((text().model_failed)(model, e)))?;
        models.set_para(Some(&para?)).map_err(|e| anyhow!("tinypar: {e}"))?;
        models.set_threads(self.threads);
        Ok(models)
    }

    fn lid(&self) -> Result<&lid::Model> {
        self.lid.get(|| {
            let mut lid = lid::Model::from_bytes(&self.read("tinylid.bin.gz")?).map_err(|e| anyhow!("tinylid: {e}"))?;
            lid.set_vad(&self.read("silero_vad.onnx.gz")?).map_err(|e| anyhow!("tinylid: {e}"))?;
            lid.set_threads(self.threads);
            Ok(lid)
        })
    }

    fn read(&self, name: &str) -> Result<Vec<u8>> {
        let mut out = Vec::new();
        GzDecoder::new(BufReader::new((self.open)(name)?))
            .read_to_end(&mut out)
            .with_context(|| (text().model_damaged)(name))?;
        Ok(out)
    }
}

/// A value loaded on first use; other threads wait for it meanwhile. After an error the next call tries again.
struct Lazy<T> {
    value: OnceLock<T>,
    loading: Mutex<()>,
}

impl<T> Lazy<T> {
    fn get(&self, load: impl FnOnce() -> Result<T>) -> Result<&T> {
        let _one_at_a_time = self.loading.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(value) = self.value.get() {
            return Ok(value);
        }
        let value = load()?;
        Ok(self.value.get_or_init(|| value))
    }
}

impl<T> Default for Lazy<T> {
    fn default() -> Self {
        Lazy { value: OnceLock::new(), loading: Mutex::default() }
    }
}

impl<T> From<T> for Lazy<T> {
    fn from(value: T) -> Self {
        Lazy { value: value.into(), loading: Mutex::default() }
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
    fn embedded_models_know_their_languages() {
        let engine = Engine::embedded(4);
        assert_eq!(engine.langs(), ["ru", "en", "uk", "sk"]);
        for lang in engine.langs() {
            assert!(engine.recognizer(lang).unwrap().langs().contains(&lang), "{lang}");
        }
        let error = engine.prepare("de").unwrap_err().to_string();
        assert!(error.contains("de") && error.contains("ru, en, uk, sk"), "{error}");
    }

    #[test]
    fn words_are_joined_with_spaces_and_breaks() {
        let w = |text: &str, join| Word { text: text.into(), start: 0.0, end: 0.0, join };
        let ws = [w("Привет,", false), w("мир.", false), w("\n\n", true), w("Дальше", false), w("!", true)];
        assert_eq!(join_words(&ws), "Привет, мир.\n\nДальше!");
        assert_eq!(join_words(&[]), "");
    }
}
