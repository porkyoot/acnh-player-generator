//! Exhaustive ordered table of [`I18nKey`] variants for catalog parity verification.

use crate::keys::I18nKey;

/// Complete list of keys verified for 100% parity across all locales.
pub(crate) const KEY_ENTRIES: &[I18nKey] = &[
    I18nKey::AppTitle,
    I18nKey::TopDumpLabel,
    I18nKey::TopReload,
    I18nKey::TopResetOutfit,
    I18nKey::TopExportGlb,
    I18nKey::TopLangToggle,
    I18nKey::CatBody,
    I18nKey::CatHair,
    I18nKey::CatCap,
    I18nKey::CatAccessory,
    I18nKey::CatTops,
    I18nKey::CatBottoms,
    I18nKey::CatSocks,
    I18nKey::CatShoes,
    I18nKey::CatBag,
    I18nKey::CatHandheld,
    I18nKey::FilterAll,
    I18nKey::SearchPlaceholder,
    I18nKey::BrowserEmpty,
    I18nKey::BrowserEquip,
    I18nKey::BrowserEquipped,
    I18nKey::CharSectionBase,
    I18nKey::CharSkinTone,
    I18nKey::CharHairColor,
    I18nKey::CharEyeColor,
    I18nKey::CharNose,
    I18nKey::CharCheek,
    I18nKey::CharEyeStyle,
    I18nKey::CharEyeExpr,
    I18nKey::CharMouthStyle,
    I18nKey::CharMouthExpr,
    I18nKey::CharAutoCapHair,
    I18nKey::CharSectionSlots,
    I18nKey::SlotEmpty,
    I18nKey::SlotShow,
    I18nKey::SlotHide,
    I18nKey::SlotRemove,
    I18nKey::SlotTweak,
    I18nKey::TweakOffsetX,
    I18nKey::TweakOffsetY,
    I18nKey::TweakOffsetZ,
    I18nKey::TweakScale,
    I18nKey::TweakRotY,
    I18nKey::TweakReset,
    I18nKey::CamFront,
    I18nKey::CamSide,
    I18nKey::CamBack,
    I18nKey::CamFace,
    I18nKey::CamReset,
    I18nKey::ViewGrid,
    I18nKey::ViewTurntable,
    I18nKey::ViewWireframe,
    I18nKey::ExportModalTitle,
    I18nKey::ExportPathLabel,
    I18nKey::ExportConfirm,
    I18nKey::ExportCancel,
    I18nKey::StatusReady,
    I18nKey::PoseLabel,
    I18nKey::PoseTPose,
    I18nKey::PoseRelaxed,
    I18nKey::PoseWave,
    I18nKey::PoseCheer,
    I18nKey::PoseHoldTool,
    I18nKey::PoseThink,
    I18nKey::PoseSurprise,
    I18nKey::PoseShy,
    I18nKey::PoseSit,
    I18nKey::PoseSleep,
    I18nKey::ExprLabel,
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
    I18nKey::PresetsSection,
    I18nKey::PresetsNameHint,
    I18nKey::PresetsSave,
    I18nKey::PresetsLoad,
    I18nKey::PresetsDelete,
    I18nKey::PresetsEmpty,
    I18nKey::PresetsSavedStatus,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_i18n_key_entry_matches_its_discriminant_and_kebab_id() {
        assert_eq!(KEY_ENTRIES.len(), 87);
        for (idx, &key) in KEY_ENTRIES.iter().enumerate() {
            assert_eq!(key as usize, idx);
            assert!(key.id().contains('-'));
        }
    }
}
