//! CLI argument parser supporting both interactive Studio GUI and headless `.glb` export.

use std::path::{Path, PathBuf};

use acnh_core::{CharacterPose, CheekStyle, FaceExpression, NoseStyle, OutfitState, WardrobeSlot};
use acnh_io::{IoError, export_outfit_glb, scan_dump};
use acnh_tokens::{eye_color_rgb, hair_color_rgb, skin_tone_rgb};
use clap::{Args, Parser, Subcommand};

/// Command-line arguments for `acnh-wardrobe`.
#[derive(Debug, Parser)]
#[command(
    name = "acnh-wardrobe",
    version,
    about = "ACNH Player Wardrobe Explorer & Rigged GLB Exporter"
)]
pub(crate) struct CliArgs {
    /// Path to the extracted `ACNH2.0` dump directory.
    #[arg(long, default_value = "ACNH2.0", global = true)]
    pub dump_dir: PathBuf,
    /// Optional headless command (launches desktop Studio GUI when omitted).
    #[command(subcommand)]
    pub command: Option<CliCommand>,
}

use crate::state_types::validate_outfit_variants;
use crate::ui_capture::RenderUiCliOpts;

/// Supported CLI subcommands.
#[derive(Debug, Subcommand)]
pub(crate) enum CliCommand {
    /// Compose and export a rigged glTF 2.0 (`.glb`) character without opening a window.
    Export(Box<ExportCliOpts>),
    /// Render the complete studio UI and 3D viewport headlessly into a `.png` screenshot.
    #[command(visible_alias = "screenshot")]
    RenderUi(Box<RenderUiCliOpts>),
}

/// Headless `.glb` export flags.
#[derive(Debug, Clone, Args)]
pub(crate) struct ExportCliOpts {
    /// Output `.glb` file path.
    #[arg(long, default_value = "exports/player_outfit.glb")]
    pub out: PathBuf,
    /// Skin tone index (`0..=7`).
    #[arg(long, default_value_t = 1)]
    pub skin_tone: usize,
    /// Hair color index (`0..=15`).
    #[arg(long, default_value_t = 1)]
    pub hair_color: usize,
    /// Eye iris color index (`0..=7`).
    #[arg(long, default_value_t = 0)]
    pub eye_color: usize,
    /// Nose style (`0`, `1`, or `2`).
    #[arg(long, default_value_t = 0)]
    pub nose: u8,
    /// Cheek blush (`0` = none, `1..=3` = blush styles `0..=2`).
    #[arg(long, default_value_t = 1)]
    pub cheek: u8,
    /// Optional Eye style ID (e.g. `PlayerEyeBite00`).
    #[arg(long)]
    pub eye: Option<String>,
    /// Optional Mouth style ID (e.g. `PlayerMouth00`).
    #[arg(long)]
    pub mouth: Option<String>,
    /// Optional Hair variant ID (e.g. `PlayerHair00`).
    #[arg(long)]
    pub hair: Option<String>,
    /// Optional Cap/Hat variant ID (e.g. `CapHatAcorn0`).
    #[arg(long)]
    pub cap: Option<String>,
    /// Optional Accessory variant ID (e.g. `AccessoryGlassBirthday0`).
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
    /// Optional Handheld tool/umbrella variant ID.
    #[arg(long)]
    pub handheld: Option<String>,
    /// Optional skeletal pose (`tpose`, `relaxed`, `wave`, `cheer`, `hold_tool`, `think`, `surprise`, `shy`, `sit`, `sleep`).
    #[arg(long)]
    pub pose: Option<String>,
    /// Optional ACNH reaction expression (`neutral`, `happy`, `joy`, `glee`, `surprised`, `angry`, `sad`, `sleepy`, `smug`, `shy`, `curious`).
    #[arg(long)]
    pub expression: Option<String>,
}

/// Converts [`ExportCliOpts`] into a domain [`OutfitState`].
fn build_outfit_from_cli(opts: &ExportCliOpts) -> OutfitState {
    let mut outfit = OutfitState::default();
    apply_cli_face_config(&mut outfit.face, opts);
    for (slot, val) in [
        (WardrobeSlot::Hair, &opts.hair),
        (WardrobeSlot::Cap, &opts.cap),
        (WardrobeSlot::Accessory, &opts.accessory),
        (WardrobeSlot::Tops, &opts.top),
        (WardrobeSlot::Bottoms, &opts.bottom),
        (WardrobeSlot::Socks, &opts.socks),
        (WardrobeSlot::Shoes, &opts.shoes),
        (WardrobeSlot::Bag, &opts.bag),
        (WardrobeSlot::Handheld, &opts.handheld),
    ] {
        if let Some(id) = val {
            outfit.equip(slot, id.clone());
        }
    }
    if let Some(pose) = opts.pose.as_deref().and_then(CharacterPose::from_slug) {
        outfit.pose = pose;
    }
    outfit
}

fn apply_cli_face_config(face: &mut acnh_core::FaceConfig, opts: &ExportCliOpts) {
    face.skin_tone_idx = opts.skin_tone.min(7);
    face.skin_rgb = skin_tone_rgb(face.skin_tone_idx);
    face.hair_color_idx = opts.hair_color.min(15);
    face.hair_rgb = hair_color_rgb(face.hair_color_idx);
    face.eye_color_idx = opts.eye_color.min(7);
    face.eye_rgb = eye_color_rgb(face.eye_color_idx);
    face.nose = match opts.nose {
        1 => NoseStyle::Nose01,
        2 => NoseStyle::Nose02,
        _ => NoseStyle::Nose00,
    };
    face.cheek = match opts.cheek {
        0 => CheekStyle::None,
        2 => CheekStyle::Style1,
        3 => CheekStyle::Style2,
        _ => CheekStyle::Style0,
    };
    if let Some(ref eye) = opts.eye {
        face.eye_id.clone_from(eye);
    }
    if let Some(ref mouth) = opts.mouth {
        face.mouth_id.clone_from(mouth);
    }
    if let Some(expr) = opts
        .expression
        .as_deref()
        .and_then(FaceExpression::from_slug)
    {
        expr.apply_to(face);
    }
}

/// Executes headless CLI `.glb` export and returns a human-readable summary message.
///
/// # Errors
///
/// Returns [`IoError`] if scanning `dump_dir` or writing `opts.out` fails.
pub fn run_headless_export(dump_dir: &Path, opts: &ExportCliOpts) -> Result<String, IoError> {
    let catalog = scan_dump(dump_dir)?;
    let outfit = build_outfit_from_cli(opts);
    validate_outfit_variants(&catalog, &outfit)?;
    let summary = export_outfit_glb(dump_dir, &catalog, &outfit, &opts.out)?;
    Ok(format!(
        "Exported rigged GLB to {} ({} bytes, {} triangles, {} joints)",
        opts.out.display(),
        summary.glb_bytes.len(),
        summary.triangle_count,
        summary.joint_count,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_outfit_from_cli_maps_tints_features_and_slots() {
        let opts = ExportCliOpts {
            out: PathBuf::from("out.glb"),
            skin_tone: 4,
            hair_color: 9,
            eye_color: 3,
            nose: 2,
            cheek: 0,
            eye: Some(String::from("PlayerEyeBite00")),
            mouth: None,
            hair: Some(String::from("PlayerHair01")),
            cap: Some(String::from("CapHatAcorn0")),
            accessory: None,
            top: None,
            bottom: None,
            socks: None,
            shoes: None,
            bag: None,
            handheld: None,
            pose: Some(String::from("wave")),
            expression: Some(String::from("joy")),
        };
        let state = build_outfit_from_cli(&opts);
        assert_eq!(state.face.nose, NoseStyle::Nose02);
        assert_eq!(state.face.cheek, CheekStyle::None);
        assert_eq!(state.face.eye_id, "PlayerEyeBite00");
        assert_eq!(state.face.eye_frame, 5);
        assert_eq!(state.face.mouth_frame, 2);
        assert_eq!(state.pose, CharacterPose::Wave);
        assert_eq!(state.slots.len(), 2);
    }
}
