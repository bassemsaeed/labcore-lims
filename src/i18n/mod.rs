use crate::domain::Language;

/// Returns Arabic or English string cleanly based on active language.
#[inline]
pub fn tr<'a>(lang: Language, ar: &'a str, en: &'a str) -> &'a str {
    match lang {
        Language::Arabic => ar,
        Language::English => en,
    }
}
