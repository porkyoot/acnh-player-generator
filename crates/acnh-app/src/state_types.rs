//! Leaf UI state enums, scene counters, category key mapping, and `.glb` path normalizer.

use std::path::PathBuf;

use acnh_core::{CatalogIndex, Category, CharacterPose, FaceExpression, OutfitState};
use acnh_i18n::I18nKey;
use acnh_io::IoError;

/// Explicit binary UI toggle avoiding multi-boolean struct anti-patterns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum ToggleFlag {
    /// Disabled state.
    #[default]
    Off,
    /// Enabled state.
    On,
}

impl ToggleFlag {
    /// Returns `true` when [`Self::On`].
    #[must_use]
    pub(crate) const fn is_on(self) -> bool {
        matches!(self, Self::On)
    }

    /// Flips between [`Self::On`] and [`Self::Off`].
    pub(crate) fn flip(&mut self) {
        *self = match *self {
            Self::Off => Self::On,
            Self::On => Self::Off,
        };
    }
}

/// Modal state for `.glb` path selection and export confirmation.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) enum ExportModalState {
    /// Modal hidden.
    #[default]
    Closed,
    /// Modal open with user-editable output `.glb` path.
    Open {
        /// Destination file path text.
        path_text: String,
    },
}

/// Live mesh/joint counters displayed in the bottom status bar.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct SceneStats {
    pub meshes: usize,
    pub triangles: usize,
    pub joints: usize,
}

/// Maps a [`Category`] to its localized [`I18nKey`].
#[must_use]
pub(crate) const fn category_i18n_key(cat: Category) -> I18nKey {
    match cat {
        Category::Body => I18nKey::CatBody,
        Category::Hair => I18nKey::CatHair,
        Category::Cap => I18nKey::CatCap,
        Category::Accessory => I18nKey::CatAccessory,
        Category::Tops => I18nKey::CatTops,
        Category::Bottoms => I18nKey::CatBottoms,
        Category::Socks => I18nKey::CatSocks,
        Category::Shoes => I18nKey::CatShoes,
        Category::Bag => I18nKey::CatBag,
        Category::Handheld => I18nKey::CatHandheld,
    }
}

/// Maps a [`CharacterPose`] to its localized [`I18nKey`].
#[must_use]
pub(crate) const fn pose_i18n_key(pose: CharacterPose) -> I18nKey {
    match pose {
        CharacterPose::TPose => I18nKey::PoseTPose,
        CharacterPose::Relaxed => I18nKey::PoseRelaxed,
        CharacterPose::Wave => I18nKey::PoseWave,
        CharacterPose::Cheer => I18nKey::PoseCheer,
        CharacterPose::HoldTool => I18nKey::PoseHoldTool,
        CharacterPose::Think => I18nKey::PoseThink,
        CharacterPose::Surprise => I18nKey::PoseSurprise,
        CharacterPose::Shy => I18nKey::PoseShy,
        CharacterPose::Sit => I18nKey::PoseSit,
        CharacterPose::Sleep => I18nKey::PoseSleep,
    }
}

/// Maps a [`FaceExpression`] to its localized [`I18nKey`].
#[must_use]
pub(crate) const fn expression_i18n_key(expr: FaceExpression) -> I18nKey {
    const KEYS: [I18nKey; 11] = [
        I18nKey::ExprNeutral,
        I18nKey::ExprHappy,
        I18nKey::ExprJoy,
        I18nKey::ExprGlee,
        I18nKey::ExprSurprised,
        I18nKey::ExprAngry,
        I18nKey::ExprSad,
        I18nKey::ExprSleepy,
        I18nKey::ExprSmug,
        I18nKey::ExprShy,
        I18nKey::ExprCurious,
    ];
    KEYS[expr as usize]
}

/// Ensures an export path ends with `.glb` and falls back to `exports/player_outfit.glb`.
#[must_use]
pub(crate) fn ensure_glb_path(raw: &str) -> PathBuf {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return PathBuf::from("exports/player_outfit.glb");
    }
    let mut path = PathBuf::from(trimmed);
    let has_glb = path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("glb"));
    if !has_glb {
        path.set_extension("glb");
    }
    path
}

/// Validates that every face and equipped slot variant ID in `outfit` exists in `catalog`.
///
/// # Errors
///
/// Returns [`IoError::Json`] if any variant ID is absent from a non-empty `catalog`.
pub(crate) fn validate_outfit_variants(
    catalog: &CatalogIndex,
    outfit: &OutfitState,
) -> Result<(), IoError> {
    if catalog.groups.is_empty() {
        return Ok(());
    }
    for id in [&outfit.face.eye_id, &outfit.face.mouth_id]
        .into_iter()
        .chain(outfit.slots.values().map(|s| &s.variant_id))
    {
        if catalog.find_variant(id).is_none() {
            return Err(IoError::Json(format!(
                "unknown variant ID `{id}` in ACNH2.0 catalog"
            )));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggle_glb_path_and_category_i18n_keys_map_accurately() {
        let mut flag = ToggleFlag::Off;
        assert!(!flag.is_on());
        flag.flip();
        assert!(flag.is_on());
        flag.flip();
        assert!(!flag.is_on());

        assert_eq!(
            ensure_glb_path("  "),
            PathBuf::from("exports/player_outfit.glb")
        );
        assert_eq!(ensure_glb_path("out/hero"), PathBuf::from("out/hero.glb"));
        assert_eq!(
            ensure_glb_path("out/hero.glb"),
            PathBuf::from("out/hero.glb")
        );
        assert_eq!(category_i18n_key(Category::Cap), I18nKey::CatCap);
        assert_eq!(category_i18n_key(Category::Handheld), I18nKey::CatHandheld);
        assert_eq!(pose_i18n_key(CharacterPose::Wave), I18nKey::PoseWave);
        assert_eq!(expression_i18n_key(FaceExpression::Joy), I18nKey::ExprJoy);
    }
}
