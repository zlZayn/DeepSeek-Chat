use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Supported interface languages in the order shown in Settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    Zh,
    ZhTw,
    ZhHk,
    En,
    Es,
    Ja,
    Ko,
    Fr,
    De,
    Ru,
    Pt,
    It,
}

impl Language {
    pub const ALL: [Self; 12] = [
        Self::Zh,
        Self::ZhTw,
        Self::ZhHk,
        Self::En,
        Self::Es,
        Self::Ja,
        Self::Ko,
        Self::Fr,
        Self::De,
        Self::Ru,
        Self::Pt,
        Self::It,
    ];

    /// Stable identifier used by settings and IPC.
    pub const fn code(self) -> &'static str {
        match self {
            Self::Zh => "zh",
            Self::ZhTw => "zh-tw",
            Self::ZhHk => "zh-hk",
            Self::En => "en",
            Self::Es => "es",
            Self::Ja => "ja",
            Self::Ko => "ko",
            Self::Fr => "fr",
            Self::De => "de",
            Self::Ru => "ru",
            Self::Pt => "pt",
            Self::It => "it",
        }
    }

    pub const fn html_lang(self) -> &'static str {
        match self {
            Self::Zh => "zh-CN",
            Self::ZhTw => "zh-TW",
            Self::ZhHk => "zh-HK",
            Self::En => "en",
            Self::Es => "es",
            Self::Ja => "ja",
            Self::Ko => "ko",
            Self::Fr => "fr",
            Self::De => "de",
            Self::Ru => "ru",
            Self::Pt => "pt-BR",
            Self::It => "it",
        }
    }

    /// Parses a stored language code or a system locale tag.
    ///
    /// Traditional Chinese is resolved by script and region: Hong Kong/Macau
    /// map to `zh-hk`, Taiwan and bare `zh-Hant` map to `zh-tw`, and `zh-Hans`
    /// or unspecific Chinese locales map to Simplified Chinese. The `yue` and
    /// `cmn` aliases follow the same rules.
    pub fn parse(code: &str) -> Option<Self> {
        let normalized = code.trim().to_lowercase().replace('_', "-");
        let mut parts = normalized.split('-');
        let primary = parts.next().unwrap_or("");
        match primary {
            "zh" | "yue" | "cmn" => {
                let subtags: Vec<&str> = parts.collect();
                if subtags.contains(&"hans") {
                    Some(Self::Zh)
                } else if subtags.iter().any(|part| matches!(*part, "hk" | "mo")) {
                    Some(Self::ZhHk)
                } else if subtags.iter().any(|part| matches!(*part, "tw" | "hant")) {
                    Some(Self::ZhTw)
                } else {
                    Some(Self::Zh)
                }
            }
            "en" => Some(Self::En),
            "es" => Some(Self::Es),
            "ja" => Some(Self::Ja),
            "ko" => Some(Self::Ko),
            "fr" => Some(Self::Fr),
            "de" => Some(Self::De),
            "ru" => Some(Self::Ru),
            "pt" => Some(Self::Pt),
            "it" => Some(Self::It),
            _ => None,
        }
    }
}

impl Default for Language {
    fn default() -> Self {
        sys_locale::get_locale()
            .and_then(|locale| Self::parse(&locale))
            .unwrap_or(Self::En)
    }
}

impl Serialize for Language {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.code())
    }
}

impl<'de> Deserialize<'de> for Language {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        Ok(Self::parse(&raw).unwrap_or_default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exposes_codes_and_html_languages_in_order() {
        let cases = [
            (Language::Zh, "zh", "zh-CN"),
            (Language::ZhTw, "zh-tw", "zh-TW"),
            (Language::ZhHk, "zh-hk", "zh-HK"),
            (Language::En, "en", "en"),
            (Language::Es, "es", "es"),
            (Language::Ja, "ja", "ja"),
            (Language::Ko, "ko", "ko"),
            (Language::Fr, "fr", "fr"),
            (Language::De, "de", "de"),
            (Language::Ru, "ru", "ru"),
            (Language::Pt, "pt", "pt-BR"),
            (Language::It, "it", "it"),
        ];
        assert_eq!(Language::ALL.len(), cases.len());
        for (language, code, html) in cases {
            assert_eq!(language.code(), code);
            assert_eq!(language.html_lang(), html);
            assert_eq!(Language::parse(code), Some(language));
            assert_eq!(serde_json::to_value(language).unwrap(), code);
        }
        assert_eq!(
            serde_json::from_str::<Language>("\"zh-tw\"").unwrap(),
            Language::ZhTw
        );
        assert_eq!(
            serde_json::from_str::<Language>("\"zh-hk\"").unwrap(),
            Language::ZhHk
        );
        assert_eq!(Language::parse("EN"), Some(Language::En));
        assert_eq!(Language::parse("pt_BR"), Some(Language::Pt));
        assert_eq!(Language::parse("ru-RU"), Some(Language::Ru));
        assert_eq!(Language::parse("xx"), None);
    }

    #[test]
    fn resolves_chinese_locales_by_region_and_script() {
        let cases = [
            ("zh", Language::Zh),
            ("zh-CN", Language::Zh),
            ("zh-Hans", Language::Zh),
            ("zh-Hans-CN", Language::Zh),
            ("zh-SG", Language::Zh),
            ("zh-TW", Language::ZhTw),
            ("zh_TW", Language::ZhTw),
            ("zh-Hant", Language::ZhTw),
            ("zh-Hant-TW", Language::ZhTw),
            ("zh-HK", Language::ZhHk),
            ("zh-Hant-HK", Language::ZhHk),
            ("zh-MO", Language::ZhHk),
            ("yue-HK", Language::ZhHk),
            ("cmn-Hant-TW", Language::ZhTw),
        ];
        for (locale, expected) in cases {
            assert_eq!(Language::parse(locale), Some(expected), "{locale}");
        }
    }
}
