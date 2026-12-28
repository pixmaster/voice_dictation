//! Recognition core for Android: the functions of the class `local.voicedictation.Stt`.
//! On other systems the crate is empty, so that it does not break `cargo build` for the whole project.
#![cfg(target_os = "android")]

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Mutex, OnceLock};

use anyhow::{Context, Result, anyhow, bail};
use jni::JNIEnv;
use jni::objects::{JClass, JFloatArray, JString};
use jni::sys::jstring;
use stt_core::i18n::{self, Lang};
use stt_core::{DEFAULT_BEAM, Engine, join_words};

const MODEL: &str = "en-ru-uk";
/// More threads are not faster on a phone: each step waits for the slowest one, and there are usually two fast cores.
const THREADS: usize = 2;
const AUTO: &str = "auto";

macro_rules! model {
    ($name:literal) => {
        include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../tinyasr/models/", $name)).as_slice()
    };
}

/// The models are inside the library: they cannot be opened from the APK as regular files.
fn model_file(name: &str) -> Result<&'static [u8]> {
    Ok(match name {
        "en-ru-uk.tzf.gz" => model!("en-ru-uk.tzf.gz"),
        "silero_vad.onnx.gz" => model!("silero_vad.onnx.gz"),
        "tinylid.bin.gz" => model!("tinylid.bin.gz"),
        "tinypar.tpar.gz" => model!("tinypar.tpar.gz"),
        _ => bail!("no model {name}"),
    })
}

/// One model per process, shared by voice input and the floating button.
fn engine() -> Result<&'static Engine> {
    static ENGINE: OnceLock<Engine> = OnceLock::new();
    static LOADING: Mutex<()> = Mutex::new(());
    let _one_at_a_time = LOADING.lock().unwrap_or_else(|e| e.into_inner());
    if ENGINE.get().is_none() {
        let _ = ENGINE.set(Engine::load_with(model_file, MODEL, THREADS)?);
    }
    ENGINE.get().context("the model is not loaded")
}

/// An error or a panic becomes a Java exception instead of crashing the app.
fn guard<T>(env: &mut JNIEnv, fallback: T, body: impl FnOnce(&mut JNIEnv) -> Result<T>) -> T {
    let result = catch_unwind(AssertUnwindSafe(|| body(env))).unwrap_or_else(|_| {
        Err(anyhow!(match i18n::current() {
            Lang::En => "internal recognition error",
            Lang::Ru => "внутренняя ошибка распознавания",
        }))
    });
    result.unwrap_or_else(|e| {
        let _ = env.throw_new("java/lang/IllegalStateException", format!("{e:#}"));
        fallback
    })
}

/// `ui_lang`: the language of error messages, from then on.
#[unsafe(no_mangle)]
pub extern "system" fn Java_local_voicedictation_Stt_load(mut env: JNIEnv, _: JClass, ui_lang: JString) {
    guard(&mut env, (), |env| {
        let ui_lang: String = env.get_string(&ui_lang)?.into();
        i18n::set(Lang::from_tag(&ui_lang).unwrap_or(Lang::En));
        engine().map(|_| ())
    })
}

/// `pcm`: mono 16 kHz. An empty string means there is no speech.
#[unsafe(no_mangle)]
pub extern "system" fn Java_local_voicedictation_Stt_transcribe(
    mut env: JNIEnv,
    _: JClass,
    pcm: JFloatArray,
    lang: JString,
) -> jstring {
    guard(&mut env, std::ptr::null_mut(), |env| {
        let mut samples = vec![0.0; env.get_array_length(&pcm)? as usize];
        env.get_float_array_region(&pcm, 0, &mut samples)?;
        let mut lang: String = env.get_string(&lang)?.into();
        let engine = engine()?;
        if lang == AUTO {
            lang = engine.detect(&samples).map(|(lang, _)| lang).unwrap_or_default();
        }
        let text = if lang.is_empty() {
            String::new()
        } else {
            join_words(&engine.transcribe(&samples, &lang, DEFAULT_BEAM, |_| {})?)
        };
        Ok(env.new_string(text)?.into_raw())
    })
}
