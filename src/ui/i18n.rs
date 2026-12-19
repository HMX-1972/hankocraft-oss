// Created by Gemini Neon
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiLang {
    Ja,
    En,
}

impl UiLang {
    pub fn t(self, ja: &'static str, en: &'static str) -> &'static str {
        match self {
            UiLang::Ja => ja,
            UiLang::En => en,
        }
    }
}
