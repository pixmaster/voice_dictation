use super::Text;

pub const TEXT: Text = Text {
    cannot_open: |path| format!("cannot open {}", path.display()),
    unknown_format: |path| format!("unknown format: {}", path.display()),
    no_track: "the file has no audio track",
    no_codec_params: "the codec parameters are missing",
    unknown_codec: "the codec is not supported",
    read_failed: "error reading the file",
    rate_changes: "the sample rate changes in the middle of the file",
    decode_failed: "decoding error",
    no_sound: |path| format!("the file has no sound: {}", path.display()),
    model_damaged: |file| format!("the model file is damaged: {file}"),
    model_failed: |model, error| format!("model {model}: {error}"),
    unknown_lang: |lang, known| format!("the language {lang} is not supported, only: {known}"),
};
