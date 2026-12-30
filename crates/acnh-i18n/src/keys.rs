//! Typed translation key registry matching `locales/en.ftl` and `locales/fr.ftl`.

/// Exhaustive enumeration of every localized UI message key.
#[repr(usize)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum I18nKey {
    /// Main window title.
    AppTitle,
    /// Dump path prefix label.
    TopDumpLabel,
    /// Reload dump button.
    TopReload,
    /// Reset outfit button.
    TopResetOutfit,
    /// Primary export `.glb` CTA.
    TopExportGlb,
    /// Locale toggle label.
    TopLangToggle,
    /// Switch to dark theme tooltip.
    TopThemeDark,
    /// Switch to light theme tooltip.
    TopThemeLight,
    /// Face & Body category tab.
    CatBody,
    /// Hair category tab.
    CatHair,
    /// Headwear (`Cap`) category tab.
    CatCap,
    /// Accessories category tab.
    CatAccessory,
    /// Tops category tab.
    CatTops,
    /// Bottoms category tab.
    CatBottoms,
    /// Socks category tab.
    CatSocks,
    /// Shoes category tab.
    CatShoes,
    /// Bags category tab.
    CatBag,
    /// Handheld items category tab.
    CatHandheld,
    /// All-subtypes filter chip.
    FilterAll,
    /// Search input placeholder.
    SearchPlaceholder,
    /// Empty browser state message.
    BrowserEmpty,
    /// Equip action label.
    BrowserEquip,
    /// Equipped badge label.
    BrowserEquipped,
    /// Base character inspector heading.
    CharSectionBase,
    /// Skin tone selector label.
    CharSkinTone,
    /// Hair color selector label.
    CharHairColor,
    /// Eye iris color selector label.
    CharEyeColor,
    /// Nose shape selector label.
    CharNose,
    /// Cheek blush selector label.
    CharCheek,
    /// Eye style selector label.
    CharEyeStyle,
    /// Eye expression frame slider label.
    CharEyeExpr,
    /// Mouth style selector label.
    CharMouthStyle,
    /// Mouth expression frame slider label.
    CharMouthExpr,
    /// Auto cap-compatible hair toggle label.
    CharAutoCapHair,
    /// Equipped slots heading.
    CharSectionSlots,
    /// Empty slot placeholder.
    SlotEmpty,
    /// Show slot button.
    SlotShow,
    /// Hide slot button.
    SlotHide,
    /// Remove slot item button.
    SlotRemove,
    /// Transform fine-tune collapsible heading.
    SlotTweak,
    /// X offset slider label.
    TweakOffsetX,
    /// Y offset slider label.
    TweakOffsetY,
    /// Z offset slider label.
    TweakOffsetZ,
    /// Uniform scale slider label.
    TweakScale,
    /// Y-axis rotation slider label.
    TweakRotY,
    /// Reset slot transform button.
    TweakReset,
    /// Front camera preset.
    CamFront,
    /// Side camera preset.
    CamSide,
    /// Back camera preset.
    CamBack,
    /// Face close-up camera preset.
    CamFace,
    /// Reset camera button.
    CamReset,
    /// Ground grid toggle.
    ViewGrid,
    /// Turntable auto-rotation toggle.
    ViewTurntable,
    /// Wireframe overlay toggle.
    ViewWireframe,
    /// Export modal dialog title.
    ExportModalTitle,
    /// Output `.glb` path field label.
    ExportPathLabel,
    /// Confirm export button.
    ExportConfirm,
    /// Cancel export button.
    ExportCancel,
    /// Ready status message.
    StatusReady,
    /// Pose strip label.
    PoseLabel,
    /// Neutral T-pose label.
    PoseTPose,
    /// Relaxed standing pose label.
    PoseRelaxed,
    /// Greeting wave pose label.
    PoseWave,
    /// Celebration cheer pose label.
    PoseCheer,
    /// Tool-holding pose label.
    PoseHoldTool,
    /// Thoughtful pose label.
    PoseThink,
    /// Startled surprise pose label.
    PoseSurprise,
    /// Bashful shy pose label.
    PoseShy,
    /// Sitting pose label.
    PoseSit,
    /// Sleepy doze pose label.
    PoseSleep,
    /// Facial expression / emote strip label.
    ExprLabel,
    /// Neutral smile expression.
    ExprNeutral,
    /// Happy open smile expression.
    ExprHappy,
    /// Iconic Joy `^ ^` expression.
    ExprJoy,
    /// Delighted `> <` expression.
    ExprGlee,
    /// Wide-eyed shock expression.
    ExprSurprised,
    /// Angry furrowed expression.
    ExprAngry,
    /// Sad drooping expression.
    ExprSad,
    /// Sleepy closed-eye expression.
    ExprSleepy,
    /// Smug half-lidded expression.
    ExprSmug,
    /// Bashful shy expression.
    ExprShy,
    /// Curious upward glance expression.
    ExprCurious,
    /// Saved outfits section heading.
    PresetsSection,
    /// Outfit preset name input placeholder.
    PresetsNameHint,
    /// Save current outfit button.
    PresetsSave,
    /// Load saved outfit button.
    PresetsLoad,
    /// Delete saved outfit button.
    PresetsDelete,
    /// Empty saved outfits notice.
    PresetsEmpty,
    /// Saved outfit confirmation prefix.
    PresetsSavedStatus,
}

impl I18nKey {
    /// Maps the enum variant to its Fluent message identifier in `*.ftl`.
    #[must_use]
    pub const fn id(self) -> &'static str {
        crate::key_ids::KEY_IDS[self as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_id_lookup_maps_endpoints_to_kebab_case() {
        assert_eq!(I18nKey::AppTitle.id(), "app-title");
        assert_eq!(I18nKey::PresetsSavedStatus.id(), "presets-saved-status");
    }
}
