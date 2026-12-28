use super::Text;

pub const TEXT: Text = Text {
    about: "Transcribes audio files into text, entirely on this computer",
    files: "Audio files: wav, mp3, m4a, mp4, flac, ogg, mkv",
    lang: "Language (ru, en, uk ...); auto: detect from the recording",
    model: "Model: file name from the models folder without .tzf.gz",
    models_dir: "Models folder; by default en-ru-uk is built in, and other models are taken from tinyasr/models",
    threads: "Recognition threads",
    beam: "Beam width: 1 is faster, 4 is more accurate",
    words: "Print one word per line with timestamps",
    loaded: |model, ms| format!("model {model} loaded in {ms:.0} ms"),
    failed: |files| format!("files not processed: {files}"),
    no_speech: "no speech found",
    detected: |lang, percent| format!("language: {lang} ({percent:.0}%)"),
    timing: |t| {
        format!(
            "sound {:.1} s | reading {:.0} ms | language {:.0} ms | recognition {:.0} ms ({:.0}x)",
            t.sound,
            t.read,
            t.detect,
            t.recognize,
            t.speed()
        )
    },
};
