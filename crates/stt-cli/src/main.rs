use std::path::{Path, PathBuf};
use std::time::Instant;

use anyhow::{Context, Result};
use clap::Parser;
use stt_core::{DEFAULT_BEAM, Engine, SAMPLE_RATE, audio, join_words};

/// Расшифровка аудиофайлов в текст, полностью на этом компьютере.
#[derive(Parser)]
#[command(name = "stt", version)]
struct Args {
    /// Аудиофайлы: wav, mp3, m4a, mp4, flac, ogg, mkv
    #[arg(required = true)]
    files: Vec<PathBuf>,
    /// Язык (ru, en, uk ...); auto: определить по записи
    #[arg(short, long, default_value = "auto")]
    lang: String,
    /// Модель: имя файла из папки моделей без .tzf.gz
    #[arg(short, long, default_value = "en-ru-uk")]
    model: String,
    /// Папка с моделями
    #[arg(long, default_value = "tinyasr/models")]
    models_dir: PathBuf,
    /// Потоков на распознавание
    #[arg(short, long, default_value_t = 4)]
    threads: usize,
    /// Ширина луча: 1 быстрее, 4 точнее
    #[arg(long, default_value_t = DEFAULT_BEAM)]
    beam: usize,
    /// Печатать по одному слову с временем
    #[arg(long)]
    words: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let t = Instant::now();
    let engine = Engine::load(&args.models_dir, &args.model, args.threads)?;
    eprintln!("модель {} загружена за {:.0} мс", args.model, ms(t));

    let (mut failed, many) = (0, args.files.len() > 1);
    for file in &args.files {
        if many {
            println!("# {}", file.display());
        }
        if let Err(e) = run(&engine, &args, file) {
            eprintln!("{}: {e:#}", file.display());
            failed += 1;
        }
    }
    if failed > 0 {
        anyhow::bail!("не обработано файлов: {failed}");
    }
    Ok(())
}

fn run(engine: &Engine, args: &Args, file: &Path) -> Result<()> {
    let t = Instant::now();
    let pcm = audio::load(file)?;
    let (decode, secs) = (ms(t), pcm.len() as f64 / SAMPLE_RATE as f64);

    let t = Instant::now();
    let lang = if args.lang == "auto" {
        let (lang, p) = engine.detect(&pcm).context("речь не найдена")?;
        eprintln!("язык: {lang} ({:.0}%)", p * 100.0);
        lang
    } else {
        args.lang.clone()
    };
    let detect = ms(t);

    let t = Instant::now();
    let words = engine.transcribe(&pcm, &lang, args.beam, |_| {})?;
    let asr = ms(t);
    if args.words {
        for w in words.iter().filter(|w| !w.text.trim().is_empty()) {
            println!("{:8.2} {:8.2}  {}", w.start, w.end, w.text);
        }
    } else {
        println!("{}", join_words(&words));
    }
    eprintln!(
        "звук {secs:.1} с | чтение {decode:.0} мс | язык {detect:.0} мс | распознавание {asr:.0} мс ({:.0}x)",
        secs * 1000.0 / asr
    );
    Ok(())
}

fn ms(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1000.0
}
