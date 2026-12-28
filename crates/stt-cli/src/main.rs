mod text;

use std::path::{Path, PathBuf};
use std::time::Instant;

use anyhow::{Context, Result};
use clap::Parser;
use stt_core::i18n::{self, Lang};
use stt_core::{DEFAULT_BEAM, EMBEDDED_MODEL, Engine, SAMPLE_RATE, audio, join_words};
use text::{Timing, text};

#[derive(Parser)]
#[command(name = "stt", version, about = text().about)]
struct Args {
    #[arg(required = true, help = text().files)]
    files: Vec<PathBuf>,
    #[arg(short, long, default_value = "auto", help = text().lang)]
    lang: String,
    #[arg(short, long, default_value = EMBEDDED_MODEL, help = text().model)]
    model: String,
    #[arg(long, help = text().models_dir)]
    models_dir: Option<PathBuf>,
    #[arg(short, long, default_value_t = 4, help = text().threads)]
    threads: usize,
    #[arg(long, default_value_t = DEFAULT_BEAM, help = text().beam)]
    beam: usize,
    #[arg(long, help = text().words)]
    words: bool,
}

fn main() -> Result<()> {
    i18n::set(Lang::system()); // before parsing: --help is translated too
    let args = Args::parse();
    let t = Instant::now();
    let engine = match &args.models_dir {
        None if args.model == EMBEDDED_MODEL => Engine::embedded(args.threads)?,
        dir => Engine::load(dir.as_deref().unwrap_or(Path::new("tinyasr/models")), &args.model, args.threads)?,
    };
    eprintln!("{}", (text().loaded)(&args.model, ms(t)));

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
        anyhow::bail!((text().failed)(failed));
    }
    Ok(())
}

fn run(engine: &Engine, args: &Args, file: &Path) -> Result<()> {
    let t = Instant::now();
    let pcm = audio::load(file)?;
    let (read, sound) = (ms(t), pcm.len() as f64 / SAMPLE_RATE as f64);

    let t = Instant::now();
    let lang = if args.lang == "auto" {
        let (lang, p) = engine.detect(&pcm).context(text().no_speech)?;
        eprintln!("{}", (text().detected)(&lang, p * 100.0));
        lang
    } else {
        args.lang.clone()
    };
    let detect = ms(t);

    let t = Instant::now();
    let words = engine.transcribe(&pcm, &lang, args.beam, |_| {})?;
    let recognize = ms(t);
    if args.words {
        for w in words.iter().filter(|w| !w.text.trim().is_empty()) {
            println!("{:8.2} {:8.2}  {}", w.start, w.end, w.text);
        }
    } else {
        println!("{}", join_words(&words));
    }
    eprintln!("{}", (text().timing)(&Timing { sound, read, detect, recognize }));
    Ok(())
}

fn ms(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1000.0
}
