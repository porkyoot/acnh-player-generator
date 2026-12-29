//! UI locale identifier and toggle helpers.

/// Supported human-facing UI locales.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Locale {
    /// English (`en-US`).
    #[default]
    En,
    /// French (`fr-FR`).
    Fr,
}

impl Locale {
    /// Returns the BCP-47 short language code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::En => "en-US",
            Self::Fr => "fr-FR",
        }
    }

    /// Toggles between English and French.
    #[must_use]
    pub const fn toggle(self) -> Self {
        match self {
            Self::En => Self::Fr,
            Self::Fr => Self::En,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locale_toggle_and_codes_round_trip() {
        let en = Locale::default();
        assert_eq!(en.code(), "en-US");
        let fr = en.toggle();
        assert_eq!(fr, Locale::Fr);
        assert_eq!(fr.code(), "fr-FR");
        assert_eq!(fr.toggle(), Locale::En);
    }
}
