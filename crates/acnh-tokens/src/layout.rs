//! Layout spacing, panel widths, corner radii, and responsive card-grid math.

/// Default left asset browser panel width in logical pixels.
pub const PANEL_LEFT_WIDTH_PX: f32 = 340.0;
/// Default right character & outfit inspector width in logical pixels.
pub const PANEL_RIGHT_WIDTH_PX: f32 = 330.0;
/// Width of an item card in the browser grid.
pub const CARD_WIDTH_PX: f32 = 148.0;
/// Square thumbnail preview dimension in pixels.
pub const THUMB_SIZE_PX: u32 = 96;
/// Small corner radius for chips and buttons.
pub const CORNER_RADIUS_SM: u8 = 6;
/// Medium corner radius for cards and panels.
pub const CORNER_RADIUS_MD: u8 = 12;
/// Extra-small spacing step.
pub const SPACING_XS: f32 = 4.0;
/// Small spacing step.
pub const SPACING_SM: f32 = 8.0;
/// Medium spacing step.
pub const SPACING_MD: f32 = 14.0;

/// Computes how many browser item cards fit per row inside `available_width` (`1..=12`).
#[must_use]
pub fn grid_columns_for_width(available_width: f32) -> usize {
    let step = CARD_WIDTH_PX + SPACING_SM;
    let mut used = CARD_WIDTH_PX;
    let mut cols = 1;
    while cols < 12 && used + step <= available_width + 1e-3 {
        cols += 1;
        used += step;
    }
    cols
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_columns_for_width_scales_with_panel_width() {
        assert_eq!(grid_columns_for_width(0.0), 1);
        assert_eq!(grid_columns_for_width(CARD_WIDTH_PX), 1);
        assert_eq!(grid_columns_for_width(CARD_WIDTH_PX + 1.0), 1);
        assert_eq!(grid_columns_for_width(2.0 * CARD_WIDTH_PX), 1);
        assert_eq!(grid_columns_for_width(2.0 * CARD_WIDTH_PX + SPACING_SM), 2);
        assert_eq!(
            grid_columns_for_width(3.0 * CARD_WIDTH_PX + 2.0 * SPACING_SM),
            3
        );
        assert_eq!(grid_columns_for_width(5000.0), 12);
    }
}
