use super::Text;

pub const TEXT: Text = Text {
    cannot_open: |path| format!("nepodarilo sa otvoriť {}", path.display()),
    unknown_format: |path| format!("neznámy formát: {}", path.display()),
    no_track: "súbor neobsahuje zvukovú stopu",
    no_codec_params: "chýbajú parametre kodeku",
    unknown_codec: "kodek nie je podporovaný",
    read_failed: "chyba pri čítaní súboru",
    rate_changes: "vzorkovacia frekvencia sa uprostred súboru mení",
    decode_failed: "chyba dekódovania",
    no_sound: |path| format!("súbor neobsahuje zvuk: {}", path.display()),
    model_damaged: |file| format!("súbor modelu je poškodený: {file}"),
    model_failed: |model, error| format!("model {model}: {error}"),
    unknown_lang: |lang, known| format!("jazyk {lang} nie je podporovaný, iba: {known}"),
};
