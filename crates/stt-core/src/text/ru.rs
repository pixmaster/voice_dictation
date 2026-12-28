use super::Text;

pub const TEXT: Text = Text {
    cannot_open: |path| format!("не удалось открыть {}", path.display()),
    unknown_format: |path| format!("неизвестный формат: {}", path.display()),
    no_track: "в файле нет звуковой дорожки",
    no_codec_params: "нет параметров кодека",
    unknown_codec: "кодек не поддерживается",
    read_failed: "ошибка чтения файла",
    rate_changes: "частота дискретизации меняется посреди файла",
    decode_failed: "ошибка декодирования",
    no_sound: |path| format!("в файле нет звука: {}", path.display()),
    model_damaged: |file| format!("файл модели повреждён: {file}"),
    model_failed: |model, error| format!("модель {model}: {error}"),
    unknown_lang: |lang, known| format!("язык {lang} не поддерживается, только: {known}"),
};
