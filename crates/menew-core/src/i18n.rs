use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    En,
    Pt,
    De,
    Es,
    Zh,
}

impl Language {
    /// Every language the interface has, in the order the settings window lists them.
    pub const ALL: [Language; 5] = [Language::En, Language::Pt, Language::De, Language::Es, Language::Zh];

    pub fn code(&self) -> &'static str {
        match self {
            Language::En => "en",
            Language::Pt => "pt",
            Language::De => "de",
            Language::Es => "es",
            Language::Zh => "zh",
        }
    }

    pub fn from_code(code: &str) -> Self {
        let prefix = code.split(['_', '-', '.']).next().unwrap_or("").to_lowercase();
        match prefix.as_str() {
            "pt" => Language::Pt,
            "de" => Language::De,
            "es" => Language::Es,
            "zh" => Language::Zh,
            _ => Language::En,
        }
    }

    /// The language of the session, in the order gettext reads it: `LANGUAGE` (a list like
    /// `pt_BR:en`, the first entry Menew has wins), then `LC_ALL`, `LC_MESSAGES` and `LANG`.
    pub fn detect() -> Self {
        Self::detect_with(|name| std::env::var(name).ok())
    }

    /// [`detect`](Self::detect) with the variables read from `var` (tests).
    pub fn detect_with(var: impl Fn(&str) -> Option<String>) -> Self {
        let get = |name: &str| var(name).filter(|v| !v.is_empty());
        let locale = get("LC_ALL").or_else(|| get("LC_MESSAGES")).or_else(|| get("LANG"));
        // like gettext, LANGUAGE is ignored when the locale is "C" (no translations at all)
        let c_locale = locale.as_deref().map(|l| l == "C" || l == "POSIX" || l.starts_with("C.")).unwrap_or(false);
        if !c_locale {
            if let Some(list) = get("LANGUAGE") {
                if let Some(lang) = list.split(':').find_map(Self::supported) {
                    return lang;
                }
            }
        }
        locale.map(|l| Self::from_code(&l)).unwrap_or(Language::En)
    }

    /// The language of a locale code, only when Menew has it.
    fn supported(code: &str) -> Option<Self> {
        let prefix = code.split(['_', '-', '.', '@']).next().unwrap_or("").to_lowercase();
        Self::ALL.into_iter().find(|l| l.code() == prefix)
    }
}

static CURRENT_LANG: AtomicU8 = AtomicU8::new(0); // 0=En, 1=Pt, 2=De, 3=Es, 4=Zh

pub fn set_language(lang: Language) {
    let val = match lang {
        Language::En => 0,
        Language::Pt => 1,
        Language::De => 2,
        Language::Es => 3,
        Language::Zh => 4,
    };
    CURRENT_LANG.store(val, Ordering::Relaxed);
}

pub fn current_language() -> Language {
    match CURRENT_LANG.load(Ordering::Relaxed) {
        1 => Language::Pt,
        2 => Language::De,
        3 => Language::Es,
        4 => Language::Zh,
        _ => Language::En,
    }
}

pub fn t(key: &'static str) -> &'static str {
    t_in(key, current_language())
}

/// Translate `key` into an explicit language (no global state; used by tests).
pub fn t_in(key: &'static str, lang: Language) -> &'static str {
    crate::strings::lookup(key, lang).unwrap_or(key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_language_detection() {
        assert_eq!(Language::from_code("pt_BR.UTF-8"), Language::Pt);
        assert_eq!(Language::from_code("de_DE.UTF-8"), Language::De);
        assert_eq!(Language::from_code("es_ES"), Language::Es);
        assert_eq!(Language::from_code("zh_CN"), Language::Zh);
        assert_eq!(Language::from_code("en_US"), Language::En);
        assert_eq!(Language::from_code("unknown"), Language::En);
    }

    fn detect(vars: &[(&str, &str)]) -> Language {
        Language::detect_with(|name| vars.iter().find(|(k, _)| *k == name).map(|(_, v)| v.to_string()))
    }

    #[test]
    fn detect_reads_the_variables_in_gettext_order() {
        assert_eq!(detect(&[]), Language::En);
        assert_eq!(detect(&[("LANG", "de_DE.UTF-8")]), Language::De);
        assert_eq!(detect(&[("LANG", "de_DE.UTF-8"), ("LC_MESSAGES", "es_ES.UTF-8")]), Language::Es);
        assert_eq!(detect(&[("LANG", "de_DE.UTF-8"), ("LC_MESSAGES", "es_ES.UTF-8"), ("LC_ALL", "zh_CN.UTF-8")]), Language::Zh);
        assert_eq!(detect(&[("LC_ALL", "zh_CN.UTF-8"), ("LANGUAGE", "pt_BR:en")]), Language::Pt);
        // the first entry Menew has wins; an empty variable counts as unset
        assert_eq!(detect(&[("LANG", "en_US.UTF-8"), ("LANGUAGE", "fr_FR:de:en")]), Language::De);
        assert_eq!(detect(&[("LANG", "es_ES.UTF-8"), ("LANGUAGE", "")]), Language::Es);
        assert_eq!(detect(&[("LANG", "es_ES.UTF-8"), ("LANGUAGE", "fr")]), Language::Es);
        // gettext ignores LANGUAGE under the C locale
        assert_eq!(detect(&[("LC_ALL", "C"), ("LANGUAGE", "de")]), Language::En);
    }

    #[test]
    fn every_key_is_translated_in_all_languages() {
        let keys = [
            "mode_apps", "mode_clipboard", "clipboard_placeholder", "clipboard_empty",
            "clipboard_hint", "apps_hint", "pinned", "age_now", "age_min", "age_hour", "age_day",
            "copied_title", "copied_body", "tray_clear_history", "tray_start_at_login",
            "shortcut_clipboard_desc",
        ];
        let langs = [Language::En, Language::Pt, Language::De, Language::Es, Language::Zh];
        for key in keys {
            for lang in langs {
                let v = t_in(key, lang);
                assert_ne!(v, key, "missing {key} for {lang:?}");
                assert!(!v.contains('\u{2014}'), "em-dash in {key}");
            }
            // the translations must actually differ from English somewhere
            assert!(langs.iter().any(|l| t_in(key, *l) != t_in(key, Language::En)), "{key}");
        }
    }

    #[test]
    fn test_translations() {
        set_language(Language::Pt);
        assert_eq!(t("tray_open_palette"), "Abrir Paleta de Comandos");
        set_language(Language::En);
        assert_eq!(t("tray_open_palette"), "Open Command Palette");
    }
}
