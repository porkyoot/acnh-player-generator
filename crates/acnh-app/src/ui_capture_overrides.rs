//! CLI outfit override flags and face/slot application helpers for headless UI captures.

use acnh_core::{CharacterPose, CheekStyle, FaceConfig, FaceExpression, NoseStyle, WardrobeSlot};
use acnh_tokens::{eye_color_rgb, hair_color_rgb, skin_tone_rgb};
use clap::Args;

use crate::state::StudioState;
use crate::state_types::ToggleFlag;

/// Optional character and slot overrides for headless UI inspection.
#[derive(Debug, Clone, Default, Args)]
pub(crate) struct UiOutfitOverrides {
    /// Optional skin tone index (`0..=7`).
    #[arg(long)]
    pub skin_tone: Option<usize>,
    /// Optional hair color index (`0..=15`).
    #[arg(long)]
    pub hair_color: Option<usize>,
    /// Optional nose shape (`0`, `1`, or `2`).
    #[arg(long)]
    pub nose: Option<u8>,
    /// Optional cheek blush (`0` = off, `1..=3` = styles `0..=2`).
    #[arg(long)]
    pub cheek: Option<u8>,
    /// Optional eye iris color index (`0..=7`).
    #[arg(long)]
    pub eye_color: Option<usize>,
    /// Optional Eye style ID.
    #[arg(long)]
    pub eye: Option<String>,
    /// Optional Mouth style ID.
    #[arg(long)]
    pub mouth: Option<String>,
    /// Optional Hair variant ID.
    #[arg(long)]
    pub hair: Option<String>,
    /// Optional Cap variant ID.
    #[arg(long)]
    pub cap: Option<String>,
    /// Optional Accessory variant ID.
    #[arg(long)]
    pub accessory: Option<String>,
    /// Optional Top variant ID.
    #[arg(long)]
    pub top: Option<String>,
    /// Optional Bottoms variant ID.
    #[arg(long)]
    pub bottom: Option<String>,
    /// Optional Socks variant ID.
    #[arg(long)]
    pub socks: Option<String>,
    /// Optional Shoes variant ID.
    #[arg(long)]
    pub shoes: Option<String>,
    /// Optional Bag variant ID.
    #[arg(long)]
    pub bag: Option<String>,
    /// Optional Handheld variant ID.
    #[arg(long)]
    pub handheld: Option<String>,
    /// Optional skeletal pose (`tpose`, `relaxed`, `wave`, `cheer`, `hold_tool`, `think`, `surprise`, `shy`, `sit`, `sleep`).
    #[arg(long)]
    pub pose: Option<String>,
    /// Optional ACNH reaction expression (`neutral`, `happy`, `joy`, `glee`, `surprised`, `angry`, `sad`, `sleepy`, `smug`, `shy`, `curious`).
    #[arg(long)]
    pub expression: Option<String>,
}

/// Applies face tints, nose/cheek shapes, expressions, pose, and equipped slot overrides.
pub(crate) fn apply_outfit_overrides(state: &mut StudioState, ov: &UiOutfitOverrides) {
    apply_face_palette(&mut state.outfit.face, ov);
    apply_face_expressions(&mut state.outfit.face, ov);
    equip_slot_overrides(state, ov);
    if let Some(pose) = ov.pose.as_deref().and_then(CharacterPose::from_slug) {
        state.outfit.pose = pose;
    }
    state.scene_dirty = ToggleFlag::On;
}

fn apply_face_palette(face: &mut FaceConfig, ov: &UiOutfitOverrides) {
    if let Some(idx) = ov.skin_tone {
        face.skin_tone_idx = idx.min(7);
        face.skin_rgb = skin_tone_rgb(face.skin_tone_idx);
    }
    if let Some(idx) = ov.hair_color {
        face.hair_color_idx = idx.min(15);
        face.hair_rgb = hair_color_rgb(face.hair_color_idx);
    }
    if let Some(n) = ov.nose {
        face.nose = [NoseStyle::Nose00, NoseStyle::Nose01, NoseStyle::Nose02]
            .get(usize::from(n))
            .copied()
            .unwrap_or(NoseStyle::Nose00);
    }
    if let Some(c) = ov.cheek {
        face.cheek = [
            CheekStyle::None,
            CheekStyle::Style0,
            CheekStyle::Style1,
            CheekStyle::Style2,
        ]
        .get(usize::from(c))
        .copied()
        .unwrap_or(CheekStyle::Style0);
    }
}

fn apply_face_expressions(face: &mut FaceConfig, ov: &UiOutfitOverrides) {
    if let Some(idx) = ov.eye_color {
        face.eye_color_idx = idx.min(7);
        face.eye_rgb = eye_color_rgb(face.eye_color_idx);
    }
    if let Some(ref eye) = ov.eye {
        face.eye_id.clone_from(eye);
    }
    if let Some(ref mouth) = ov.mouth {
        face.mouth_id.clone_from(mouth);
    }
    if let Some(expr) = ov.expression.as_deref().and_then(FaceExpression::from_slug) {
        expr.apply_to(face);
    }
}

fn equip_slot_overrides(state: &mut StudioState, ov: &UiOutfitOverrides) {
    for (slot, val) in [
        (WardrobeSlot::Hair, &ov.hair),
        (WardrobeSlot::Cap, &ov.cap),
        (WardrobeSlot::Accessory, &ov.accessory),
        (WardrobeSlot::Tops, &ov.top),
        (WardrobeSlot::Bottoms, &ov.bottom),
        (WardrobeSlot::Socks, &ov.socks),
        (WardrobeSlot::Shoes, &ov.shoes),
        (WardrobeSlot::Bag, &ov.bag),
        (WardrobeSlot::Handheld, &ov.handheld),
    ] {
        if let Some(id) = val {
            state.outfit.equip(slot, id.clone());
            state.selected_slot = slot;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apply_face_palette_and_expressions_clamp_indices_and_apply_emote() {
        let mut face = FaceConfig::default();
        let ov = UiOutfitOverrides {
            skin_tone: Some(99),
            hair_color: Some(99),
            eye_color: Some(4),
            nose: Some(2),
            cheek: Some(0),
            expression: Some(String::from("joy")),
            ..UiOutfitOverrides::default()
        };
        apply_face_palette(&mut face, &ov);
        apply_face_expressions(&mut face, &ov);
        assert_eq!(face.skin_tone_idx, 7);
        assert_eq!(face.hair_color_idx, 15);
        assert_eq!(face.eye_color_idx, 4);
        assert_eq!(face.nose, NoseStyle::Nose02);
        assert_eq!(face.cheek, CheekStyle::None);
        assert_eq!(face.eye_frame, 5);
        assert_eq!(face.mouth_frame, 2);
    }
}
