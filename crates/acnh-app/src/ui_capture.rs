//! Headless UI PNG screenshot CLI options, state configurator, and runner.

use std::path::PathBuf;

use acnh_core::Category;
use acnh_i18n::{Locale, Translator};
use acnh_io::png_writer::write_rgba_png;
use clap::Args;

use crate::camera::CameraPreset;
use crate::gpu::headless::render_headless_ui_surface;
use crate::gpu::types::AppError;
use crate::state::StudioState;
use crate::state_types::{ExportModalState, validate_outfit_variants};
use crate::ui_capture_overrides::{UiOutfitOverrides, apply_outfit_overrides};

/// CLI arguments for rendering the complete studio UI + 3D viewport to a PNG image.
#[derive(Debug, Clone, Args)]
pub(crate) struct RenderUiCliOpts {
    /// Destination `.png` file path.
    #[arg(long, default_value = "exports/ui_preview.png")]
    pub out: PathBuf,
    /// Offscreen capture width in pixels (`320..=4096`).
    #[arg(long, default_value_t = 1460)]
    pub width: u32,
    /// Offscreen capture height in pixels (`240..=4096`).
    #[arg(long, default_value_t = 900)]
    pub height: u32,
    /// Active browser category (`body`, `hair`, `cap`, `accessory`, `tops`, `bottoms`, `socks`, `shoes`, `bag`, `handheld`).
    #[arg(long)]
    pub category: Option<String>,
    /// Optional subtype chip filter inside the active category.
    #[arg(long)]
    pub subtype: Option<String>,
    /// Optional search query string in the browser panel.
    #[arg(long)]
    pub search: Option<String>,
    /// Camera framing preset (`reset`, `front`, `side`, `back`, `face`).
    #[arg(long)]
    pub camera: Option<String>,
    /// UI language (`en` or `fr`).
    #[arg(long)]
    pub lang: Option<String>,
    /// Open the `.glb` export modal dialog in the rendered screenshot.
    #[arg(long)]
    pub export_modal: bool,
    /// Optional character and wardrobe overrides layered over the default starter outfit.
    #[command(flatten)]
    overrides: UiOutfitOverrides,
}

/// Renders the studio UI headlessly to `opts.out` and returns a summary string.
///
/// # Errors
///
/// Returns [`AppError`] if Fluent catalogs, `wgpu` rendering, or writing `opts.out` fail.
pub(crate) fn run_headless_ui_render(
    dump_dir: PathBuf,
    opts: &RenderUiCliOpts,
) -> Result<String, AppError> {
    let translator = Translator::new()?;
    let mut state = StudioState::new(dump_dir, translator);
    apply_ui_capture_opts(&mut state, opts);
    validate_outfit_variants(&state.catalog, &state.outfit)?;
    let surface = render_headless_ui_surface(&mut state, [opts.width, opts.height])?;
    write_rgba_png(&opts.out, &surface)?;
    Ok(format!(
        "Rendered UI PNG to {} ({}x{}, {} meshes, {} triangles)",
        opts.out.display(),
        surface.width,
        surface.height,
        state.stats.meshes,
        state.stats.triangles,
    ))
}

fn apply_ui_capture_opts(state: &mut StudioState, opts: &RenderUiCliOpts) {
    if let Some(ref lang) = opts.lang
        && lang.eq_ignore_ascii_case("fr")
    {
        state.locale = Locale::Fr;
    }
    if let Some(cat) = opts.category.as_deref().and_then(parse_category_slug) {
        state.select_category(cat);
    }
    if let Some(ref sub) = opts.subtype {
        state.active_subtype = Some(sub.clone());
    }
    if let Some(ref q) = opts.search {
        state.search_query.clone_from(q);
    }
    if let Some(preset) = opts.camera.as_deref().and_then(parse_camera_preset) {
        state.camera.apply_preset(preset);
    }
    if opts.export_modal {
        state.export_modal = ExportModalState::Open {
            path_text: String::from("exports/player_outfit.glb"),
        };
    }
    apply_outfit_overrides(state, &opts.overrides);
}

fn parse_category_slug(raw: &str) -> Option<Category> {
    let lower = raw.trim().to_ascii_lowercase();
    Category::ALL
        .iter()
        .copied()
        .find(|c| c.slug() == lower.as_str())
}

fn parse_camera_preset(raw: &str) -> Option<CameraPreset> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "front" => Some(CameraPreset::Front),
        "side" => Some(CameraPreset::Side),
        "back" => Some(CameraPreset::Back),
        "face" => Some(CameraPreset::Face),
        "reset" => Some(CameraPreset::Reset),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use acnh_core::{CheekStyle, NoseStyle, WardrobeSlot};

    #[test]
    fn apply_ui_capture_opts_configures_locale_category_camera_and_overrides()
    -> Result<(), acnh_i18n::I18nError> {
        let tr = Translator::new()?;
        let mut state = StudioState::new(PathBuf::from("/nonexistent"), tr);
        let opts = RenderUiCliOpts {
            out: PathBuf::from("ui.png"),
            width: 1460,
            height: 900,
            category: Some(String::from("hair")),
            subtype: Some(String::from("Normal")),
            search: Some(String::from("01")),
            camera: Some(String::from("face")),
            lang: Some(String::from("fr")),
            export_modal: true,
            overrides: UiOutfitOverrides {
                skin_tone: Some(5),
                hair_color: Some(12),
                eye_color: Some(3),
                nose: Some(1),
                cheek: Some(0),
                cap: Some(String::from("CapHatAcorn0")),
                ..UiOutfitOverrides::default()
            },
        };
        apply_ui_capture_opts(&mut state, &opts);
        assert_eq!(state.locale, Locale::Fr);
        assert_eq!(state.active_category, Category::Hair);
        assert_eq!(state.active_subtype.as_deref(), Some("Normal"));
        assert!((state.camera.distance - 13.0).abs() < 1e-4);
        assert!(matches!(state.export_modal, ExportModalState::Open { .. }));
        assert_eq!(state.outfit.face.nose, NoseStyle::Nose01);
        assert_eq!(state.outfit.face.cheek, CheekStyle::None);
        assert!(state.outfit.slots.contains_key(&WardrobeSlot::Cap));
        Ok(())
    }
}
