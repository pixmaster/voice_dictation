use super::Text;

pub const TEXT: Text = Text {
    about: "Prepisuje zvukové súbory na text, úplne na tomto počítači",
    files: "Zvukové súbory: wav, mp3, m4a, mp4, flac, ogg, opus, mkv, webm",
    lang: "Jazyk (ru, en, uk, sk); auto: rozpoznať podľa nahrávky",
    model: "Iný model tinyasr namiesto vstavaných: názov súboru bez .tzf.gz",
    models_dir: "Priečinok s iným modelom; predvolene tinyasr/models",
    threads: "Počet vlákien na rozpoznávanie",
    beam: "Šírka lúča: 1 je rýchlejšie, 4 presnejšie",
    words: "Vypísať každé slovo na samostatný riadok s časom",
    loaded: |ms| format!("model načítaný za {ms:.0} ms"),
    failed: |files| format!("počet nespracovaných súborov: {files}"),
    no_speech: "nenašla sa žiadna reč",
    detected: |lang, percent| format!("jazyk: {lang} ({percent:.0}%)"),
    timing: |t| {
        format!(
            "zvuk {:.1} s | čítanie {:.0} ms | jazyk {:.0} ms | rozpoznávanie {:.0} ms ({:.0}x)",
            t.sound,
            t.read,
            t.detect,
            t.recognize,
            t.speed()
        )
    },
};
