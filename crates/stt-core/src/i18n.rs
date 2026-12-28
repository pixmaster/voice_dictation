//! Interface language, one for the whole program. The texts themselves are in the `text` module of each crate.

use std::sync::RwLock;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lang {
    En,
    Ru,
    Sk,
}

static CURRENT: RwLock<Lang> = RwLock::new(Lang::En);

impl Lang {
    pub const ALL: [Lang; 3] = [Lang::Ru, Lang::En, Lang::Sk];

    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Ru => "ru",
            Lang::Sk => "sk",
        }
    }

    /// The name in the language itself.
    pub fn name(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::Ru => "Русский",
            Lang::Sk => "Slovenčina",
        }
    }

    /// Finds the language by its code, with or without a region: `ru`, `ru-RU`.
    pub fn from_tag(tag: &str) -> Option<Lang> {
        let code = tag.split('-').next()?;
        Lang::ALL.into_iter().find(|l| l.code().eq_ignore_ascii_case(code))
    }

    /// The system language, or English if there is no translation into it.
    #[cfg(not(target_os = "android"))] // there the app passes the language itself
    pub fn system() -> Lang {
        Lang::from_tag(&system_code()).unwrap_or(Lang::En)
    }
}

/// Code of the system language without the region, for example `uk`. Empty if it is unknown.
#[cfg(not(target_os = "android"))]
pub fn system_code() -> String {
    let tag = sys_locale::get_locale().unwrap_or_default();
    tag.split('-').next().unwrap_or_default().to_ascii_lowercase()
}

pub fn current() -> Lang {
    *CURRENT.read().unwrap()
}

pub fn set(lang: Lang) {
    *CURRENT.write().unwrap() = lang;
}

#[cfg(test)]
mod tests {
    use super::Lang;

    #[test]
    fn language_is_found_by_tag() {
        for (tag, lang) in
            [("ru", Lang::Ru), ("ru-RU", Lang::Ru), ("RU-by", Lang::Ru), ("en-US", Lang::En), ("sk-SK", Lang::Sk)]
        {
            assert_eq!(Lang::from_tag(tag), Some(lang), "{tag}");
        }
        for tag in ["", "uk-UA", "de", "C", "rus", "-ru"] {
            assert_eq!(Lang::from_tag(tag), None, "{tag}");
        }
    }
}
