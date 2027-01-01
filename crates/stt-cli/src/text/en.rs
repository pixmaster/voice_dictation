use super::Text;

pub const TEXT: Text = Text {
    about: "Transcribes audio files into text, entirely on this computer",
    files: "Audio files: wav, mp3, m4a, mp4, flac, ogg, opus, mkv, webm",
    lang: "Language (ru, en, uk, sk); auto: detect from the recording",
    model: "Another tinyasr model instead of the built-in ones: file name without .tzf.gz",
    models_dir: "Folder with the other model; tinyasr/models by default",
    threads: "Recognition threads",
    beam: "Beam width: 1 is faster, 4 is more accurate",
    words: "Print one word per line with timestamps",
    loaded: |ms| format!("model loaded in {ms:.0} ms"),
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
