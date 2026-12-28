use super::Text;

pub const TEXT: Text = Text {
    about: "Расшифровка аудиофайлов в текст, полностью на этом компьютере",
    files: "Аудиофайлы: wav, mp3, m4a, mp4, flac, ogg, mkv",
    lang: "Язык (ru, en, uk ...); auto: определить по записи",
    model: "Модель: имя файла из папки моделей без .tzf.gz",
    models_dir: "Папка с моделями; по умолчанию en-ru-uk встроена, а другие модели берутся из tinyasr/models",
    threads: "Потоков на распознавание",
    beam: "Ширина луча: 1 быстрее, 4 точнее",
    words: "Печатать по одному слову с временем",
    loaded: |model, ms| format!("модель {model} загружена за {ms:.0} мс"),
    failed: |files| format!("не обработано файлов: {files}"),
    no_speech: "речь не найдена",
    detected: |lang, percent| format!("язык: {lang} ({percent:.0}%)"),
    timing: |t| {
        format!(
            "звук {:.1} с | чтение {:.0} мс | язык {:.0} мс | распознавание {:.0} мс ({:.0}x)",
            t.sound,
            t.read,
            t.detect,
            t.recognize,
            t.speed()
        )
    },
};
