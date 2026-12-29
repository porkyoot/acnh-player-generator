//! ACNH game-font detector with system `Boogaloo` and sans/monospace fallback loader.

use std::fs;
use std::path::Path;
use std::sync::Arc;

use egui::{Context, FontData, FontDefinitions, FontFamily};

const GAME_AND_BOOGALOO_CANDIDATES: &[&str] = &[
    "/usr/share/fonts/OTF/FOT-SeuratPro-B.otf",
    "/usr/share/fonts/OTF/FOT-SeuratPro-DB.otf",
    "/usr/share/fonts/OTF/FOT-RodinPro-B.otf",
    "/usr/share/fonts/TTF/FinkHeavy.ttf",
    "/usr/share/fonts/TTF/Boogaloo-Regular.ttf",
    "/usr/share/fonts/truetype/boogaloo/Boogaloo-Regular.ttf",
    "/Library/Fonts/Boogaloo-Regular.ttf",
    "C:/Windows/Fonts/Boogaloo-Regular.ttf",
];

const FALLBACK_SANS_CANDIDATES: &[&str] = &[
    "/usr/share/fonts/noto/NotoSans-Medium.ttf",
    "/usr/share/fonts/noto/NotoSans-Regular.ttf",
    "/usr/share/fonts/TTF/DejaVuSans.ttf",
    "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    "/System/Library/Fonts/Supplemental/Arial.ttf",
    "C:/Windows/Fonts/segoeui.ttf",
];

const FALLBACK_MONO_CANDIDATES: &[&str] = &[
    "/usr/share/fonts/noto/NotoSansMono-Regular.ttf",
    "/usr/share/fonts/TTF/DejaVuSansMono.ttf",
    "/usr/share/fonts/truetype/noto/NotoSansMono-Regular.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
    "/System/Library/Fonts/Supplemental/Courier New.ttf",
    "C:/Windows/Fonts/consola.ttf",
];

/// Installs studio typography and Material Design 3 Symbols Rounded icon fonts.
pub(crate) fn install_studio_fonts(ctx: &Context, dump_dir: Option<&Path>) {
    if let Some(defs) = build_font_definitions(dump_dir, GAME_AND_BOOGALOO_CANDIDATES) {
        ctx.set_fonts(defs);
    }
    egui_material_icons::initialize(ctx);
}

fn build_font_definitions(
    dump_dir: Option<&Path>,
    primary_candidates: &[&str],
) -> Option<FontDefinitions> {
    let fallback_sans = read_first_font(FALLBACK_SANS_CANDIDATES);
    let primary_bytes = find_dump_game_font(dump_dir)
        .or_else(|| read_first_font(primary_candidates))
        .or_else(|| fallback_sans.clone())?;

    let mut defs = FontDefinitions::default();
    defs.font_data.insert(
        String::from("studio_primary"),
        Arc::new(FontData::from_owned(primary_bytes)),
    );
    let prop = defs.families.entry(FontFamily::Proportional).or_default();
    prop.insert(0, String::from("studio_primary"));

    if let Some(sans_bytes) = fallback_sans {
        defs.font_data.insert(
            String::from("studio_fallback_sans"),
            Arc::new(FontData::from_owned(sans_bytes)),
        );
        prop.push(String::from("studio_fallback_sans"));
    }

    let mono_bytes = read_first_font(FALLBACK_MONO_CANDIDATES)
        .or_else(|| read_first_font(FALLBACK_SANS_CANDIDATES))
        .or_else(|| read_first_font(primary_candidates))?;
    defs.font_data.insert(
        String::from("studio_mono"),
        Arc::new(FontData::from_owned(mono_bytes)),
    );
    let mono = defs.families.entry(FontFamily::Monospace).or_default();
    mono.insert(0, String::from("studio_mono"));
    mono.push(String::from("studio_primary"));
    Some(defs)
}

fn find_dump_game_font(dump_dir: Option<&Path>) -> Option<Vec<u8>> {
    let root = dump_dir?;
    for sub in ["Font", "Fonts", "System/Font", ""] {
        let dir = if sub.is_empty() {
            root.to_path_buf()
        } else {
            root.join(sub)
        };
        if let Some(bytes) = read_first_font_in_dir(&dir) {
            return Some(bytes);
        }
    }
    None
}

fn read_first_font_in_dir(dir: &Path) -> Option<Vec<u8>> {
    let entries = fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_file()
            && p.extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("ttf") || e.eq_ignore_ascii_case("otf"))
            && let Ok(bytes) = fs::read(&p)
            && bytes.len() > 256
        {
            return Some(bytes);
        }
    }
    None
}

fn read_first_font(candidates: &[&str]) -> Option<Vec<u8>> {
    for raw in candidates {
        let p = Path::new(raw);
        if p.is_file()
            && let Ok(bytes) = fs::read(p)
            && bytes.len() > 256
        {
            return Some(bytes);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn font_loader_resolves_system_boogaloo_or_sans_fallback() {
        assert!(read_first_font(&["/nonexistent/font.ttf"]).is_none());
        let ctx = Context::default();
        install_studio_fonts(&ctx, Some(Path::new("/nonexistent")));
        if let Some(defs) = build_font_definitions(
            Some(Path::new("/nonexistent")),
            GAME_AND_BOOGALOO_CANDIDATES,
        ) {
            assert!(defs.font_data.contains_key("studio_primary"));
            assert!(defs.font_data.contains_key("studio_mono"));
        }
    }
}
