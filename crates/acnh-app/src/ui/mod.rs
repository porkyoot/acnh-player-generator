//! `egui` studio panels: top/bottom chrome, wardrobe browser, 3D viewport, and inspector.

pub(crate) mod browser;
pub(crate) mod face_selectors;
pub(crate) mod icons;
pub(crate) mod inspector;
pub(crate) mod item_card;
pub(crate) mod presets_panel;
pub(crate) mod slots_panel;
pub(crate) mod swatch_cache;
pub(crate) mod thumb_cache;
pub(crate) mod top_and_modal;
pub(crate) mod viewport_panel;
pub(crate) mod viewport_toolbar;

use egui::Ui;

use crate::state::StudioState;
use crate::ui::browser::draw_browser_panel;
use crate::ui::icons::draw_hover_toast;
use crate::ui::inspector::draw_inspector_panel;
use crate::ui::thumb_cache::ThumbnailCache;
use crate::ui::top_and_modal::{draw_bottom_bar, draw_export_modal, draw_top_bar};
use crate::ui::viewport_panel::draw_central_viewport;

/// Renders every studio panel in canonical outer-to-inner `egui` order and returns viewport pixels.
pub(crate) fn draw_studio_panels(
    root_ui: &mut Ui,
    state: &mut StudioState,
    thumbs: &mut ThumbnailCache,
    viewport_tex_id: egui::TextureId,
) -> [u32; 2] {
    state.hover_toast = None;
    draw_top_bar(root_ui, state);
    draw_bottom_bar(root_ui, state);
    draw_browser_panel(root_ui, state, thumbs);
    draw_inspector_panel(root_ui, state, thumbs);
    let extent = sanitize_viewport_extent(draw_central_viewport(root_ui, state, viewport_tex_id));
    let modal_ctx = root_ui.ctx().clone();
    draw_export_modal(&modal_ctx, state);
    draw_hover_toast(&modal_ctx, state);
    extent
}

fn sanitize_viewport_extent(raw: [u32; 2]) -> [u32; 2] {
    [raw[0].max(64), raw[1].max(64)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_viewport_extent_enforces_minimum_offscreen_dimensions() {
        assert_eq!(sanitize_viewport_extent([0, 20]), [64, 64]);
        assert_eq!(sanitize_viewport_extent([800, 600]), [800, 600]);
    }
}
