//! Pure Texte bilingual localization catalog (`en` / `fr`) backed by `fluent-bundle`.

mod key_entries;
mod key_ids;
/// Typed localization keys.
pub mod keys;
/// UI locale identifier.
pub mod locale;

use fluent_bundle::{FluentBundle, FluentResource};
use thiserror::Error;
use unic_langid::LanguageIdentifier;

pub use keys::I18nKey;
pub use locale::Locale;

const EN_FTL: &str = include_str!("../../../locales/en.ftl");
const FR_FTL: &str = include_str!("../../../locales/fr.ftl");

/// Errors produced when loading or querying Fluent localization bundles.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum I18nError {
    /// Invalid BCP-47 language identifier.
    #[error("invalid locale code `{0}`")]
    InvalidLocale(&'static str),
    /// Malformed `.ftl` resource syntax.
    #[error("failed to parse fluent resource for `{0}`")]
    ParseFailure(&'static str),
    /// Duplicate message ID inside a `.ftl` resource.
    #[error("duplicate fluent message in `{0}`")]
    DuplicateMessage(&'static str),
    /// Missing message or empty value for a registered key.
    #[error("missing message `{key}` in locale `{locale}`")]
    MissingMessage {
        /// Locale code (`en-US` or `fr-FR`).
        locale: &'static str,
        /// Missing Fluent message identifier.
        key: &'static str,
    },
}

/// Pre-validated zero-allocation bilingual translation catalog (`en` and `fr`).
#[derive(Debug, Clone)]
pub struct Translator {
    en: Vec<String>,
    fr: Vec<String>,
}

impl Translator {
    /// Parses both embedded Fluent catalogs (`en.ftl`, `fr.ftl`) and pre-resolves every [`I18nKey`].
    ///
    /// # Errors
    ///
    /// Returns [`I18nError`] if either Fluent file fails to parse or misses any [`I18nKey`].
    pub fn new() -> Result<Self, I18nError> {
        let en = resolve_catalog(Locale::En, EN_FTL)?;
        let fr = resolve_catalog(Locale::Fr, FR_FTL)?;
        Ok(Self { en, fr })
    }

    /// Returns the pre-validated localized string slice for `(locale, key)` in `O(1)`.
    #[must_use]
    pub fn text(&self, locale: Locale, key: I18nKey) -> &str {
        let table = match locale {
            Locale::En => &self.en,
            Locale::Fr => &self.fr,
        };
        table.get(key as usize).map_or(key.id(), String::as_str)
    }
}

fn resolve_catalog(locale: Locale, source: &str) -> Result<Vec<String>, I18nError> {
    let code = locale.code();
    let lang_id: LanguageIdentifier = code.parse().map_err(|_| I18nError::InvalidLocale(code))?;
    let resource =
        FluentResource::try_new(source.to_owned()).map_err(|_| I18nError::ParseFailure(code))?;
    let mut bundle = FluentBundle::new(vec![lang_id]);
    bundle
        .add_resource(resource)
        .map_err(|_| I18nError::DuplicateMessage(code))?;

    let mut entries = Vec::with_capacity(key_entries::KEY_ENTRIES.len());
    for &key in key_entries::KEY_ENTRIES {
        let msg = bundle
            .get_message(key.id())
            .ok_or(I18nError::MissingMessage {
                locale: code,
                key: key.id(),
            })?;
        let pattern = msg.value().ok_or(I18nError::MissingMessage {
            locale: code,
            key: key.id(),
        })?;
        let mut errors = Vec::new();
        let formatted = bundle.format_pattern(pattern, None, &mut errors);
        let trimmed = formatted.trim();
        if trimmed.is_empty() || !errors.is_empty() {
            return Err(I18nError::MissingMessage {
                locale: code,
                key: key.id(),
            });
        }
        entries.push(trimmed.to_owned());
    }
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bilingual_catalog_achieves_full_key_symmetry() -> Result<(), I18nError> {
        let translator = Translator::new()?;
        for &key in key_entries::KEY_ENTRIES {
            let en = translator.text(Locale::En, key);
            let fr = translator.text(Locale::Fr, key);
            assert_ne!(en, "");
            assert_ne!(fr, "");
        }
        assert_ne!(
            translator.text(Locale::En, I18nKey::AppTitle),
            translator.text(Locale::Fr, I18nKey::AppTitle)
        );
        Ok(())
    }

    #[test]
    fn resolve_catalog_rejects_malformed_duplicate_and_incomplete_resources() {
        let bad = resolve_catalog(Locale::En, "= invalid-without-id");
        assert_eq!(bad.err(), Some(I18nError::ParseFailure("en-US")));

        let dup = resolve_catalog(Locale::Fr, "app-title = un\napp-title = deux\n");
        assert_eq!(dup.err(), Some(I18nError::DuplicateMessage("fr-FR")));

        let missing = resolve_catalog(Locale::En, "app-title = Only Title\n");
        assert_eq!(
            missing.err(),
            Some(I18nError::MissingMessage {
                locale: "en-US",
                key: "top-dump-label",
            })
        );

        let blank_val = resolve_catalog(Locale::En, "app-title = { \"   \" }\n");
        assert_eq!(
            blank_val.err(),
            Some(I18nError::MissingMessage {
                locale: "en-US",
                key: "app-title",
            })
        );

        let bad_var = resolve_catalog(Locale::En, "app-title = Hello { $undefinedVar }\n");
        assert_eq!(
            bad_var.err(),
            Some(I18nError::MissingMessage {
                locale: "en-US",
                key: "app-title",
            })
        );
    }
}
