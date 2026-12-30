//! Pure UI application state, starter outfit seeding, and domain reducer actions.

use std::path::PathBuf;

use acnh_core::{AssetKind, CatalogIndex, Category, OutfitState, VariantItem, WardrobeSlot};
use acnh_i18n::{I18nKey, Locale, Translator};
use acnh_io::outfit_store::OutfitLibrary;
use acnh_io::{export_outfit_glb, scan_dump};

use crate::camera::OrbitCamera;
use crate::state_types::{ExportModalState, SceneStats, ToggleFlag, ensure_glb_path};
use crate::theme_adapter::ThemeMode;

/// Complete studio state shared across top bar, browser, 3D viewport, and inspector.
pub(crate) struct StudioState {
    pub dump_input: String,
    pub dump_root: PathBuf,
    pub catalog: CatalogIndex,
    pub outfit: OutfitState,
    pub active_category: Category,
    pub active_subtype: Option<String>,
    pub search_query: String,
    pub selected_slot: WardrobeSlot,
    pub locale: Locale,
    pub theme_mode: ThemeMode,
    pub translator: Translator,
    pub camera: OrbitCamera,
    pub grid: ToggleFlag,
    pub turntable: ToggleFlag,
    pub export_modal: ExportModalState,
    pub scene_dirty: ToggleFlag,
    pub stats: SceneStats,
    pub status_msg: String,
    pub outfit_store_path: Option<PathBuf>,
    pub outfit_library: OutfitLibrary,
    pub preset_name_input: String,
    pub auto_persist: ToggleFlag,
    pub hover_toast: Option<(egui_material_icons::MaterialIcon, String)>,
}

impl StudioState {
    /// Initializes studio state, scans `dump_root`, and equips a starter outfit if available.
    #[must_use]
    pub(crate) fn new(dump_root: PathBuf, translator: Translator) -> Self {
        let dump_input = dump_root.display().to_string();
        let ready = translator.text(Locale::En, I18nKey::StatusReady).to_owned();
        let mut state = Self {
            dump_input,
            dump_root,
            catalog: CatalogIndex::default(),
            outfit: OutfitState::default(),
            active_category: Category::Cap,
            active_subtype: None,
            search_query: String::new(),
            selected_slot: WardrobeSlot::Cap,
            locale: Locale::En,
            theme_mode: ThemeMode::Light,
            translator,
            camera: OrbitCamera::default(),
            grid: ToggleFlag::On,
            turntable: ToggleFlag::Off,
            export_modal: ExportModalState::Closed,
            scene_dirty: ToggleFlag::On,
            stats: SceneStats::default(),
            status_msg: ready,
            outfit_store_path: None,
            outfit_library: OutfitLibrary::default(),
            preset_name_input: String::new(),
            auto_persist: ToggleFlag::Off,
            hover_toast: None,
        };
        state.reload_catalog();
        state.outfit = seed_starter_outfit(&state.catalog);
        state
    }

    /// Resolves a localized UI label in `O(1)`.
    #[must_use]
    pub(crate) fn tr(&self, key: I18nKey) -> &str {
        self.translator.text(self.locale, key)
    }

    /// Re-scans `self.dump_input` on disk and marks the 3D scene dirty.
    pub(crate) fn reload_catalog(&mut self) {
        self.dump_root = PathBuf::from(self.dump_input.trim());
        match scan_dump(&self.dump_root) {
            Ok(cat) => {
                let count = cat.groups.len();
                self.catalog = cat;
                self.scene_dirty = ToggleFlag::On;
                self.status_msg = format!("{} ({count} groups)", self.tr(I18nKey::StatusReady));
            }
            Err(err) => {
                self.status_msg = format!("Dump scan error: {err}");
            }
        }
    }

    /// Resets the character back to the default starter villager outfit.
    pub(crate) fn reset_outfit(&mut self) {
        self.outfit = seed_starter_outfit(&self.catalog);
        self.scene_dirty = ToggleFlag::On;
    }

    /// Switches the active browser category and clears the subtype filter.
    pub(crate) fn select_category(&mut self, category: Category) {
        self.active_category = category;
        self.active_subtype = None;
        if let Some(slot) = WardrobeSlot::from_category(category) {
            self.selected_slot = slot;
        }
    }

    /// Applies a clicked catalog variant onto either base face (`Eye`/`Mouth`) or a [`WardrobeSlot`].
    pub(crate) fn apply_variant(&mut self, variant: &VariantItem) {
        let face = &mut self.outfit.face;
        match variant.kind {
            AssetKind::EyeTexture => face.eye_id.clone_from(&variant.id),
            AssetKind::MouthTexture => face.mouth_id.clone_from(&variant.id),
            AssetKind::StandaloneMesh
            | AssetKind::PairedTop { .. }
            | AssetKind::PairedBottom { .. }
            | AssetKind::PairedHandheld { .. }
            | AssetKind::SocksTexture => {
                if let Some(slot) = WardrobeSlot::from_category(self.active_category) {
                    self.outfit.equip(slot, variant.id.clone());
                    self.selected_slot = slot;
                }
            }
        }
        self.scene_dirty = ToggleFlag::On;
    }

    /// Checks whether `variant_id` is currently active in `category`.
    #[must_use]
    pub(crate) fn is_variant_active(&self, category: Category, variant_id: &str) -> bool {
        if category == Category::Body {
            let face = &self.outfit.face;
            return face.eye_id == variant_id || face.mouth_id == variant_id;
        }
        WardrobeSlot::from_category(category).is_some_and(|slot| {
            self.outfit
                .slots
                .get(&slot)
                .is_some_and(|eq| eq.variant_id == variant_id)
        })
    }

    /// Exports the active rigged character `.glb` to `path_text` and updates `status_msg`.
    pub(crate) fn run_glb_export(&mut self, path_text: &str) {
        let out_path = ensure_glb_path(path_text);
        match export_outfit_glb(&self.dump_root, &self.catalog, &self.outfit, &out_path) {
            Ok(sum) => {
                self.status_msg = format!(
                    "Exported {} ({} KiB, {} tris, {} joints)",
                    out_path.display(),
                    sum.glb_bytes.len() / 1024,
                    sum.triangle_count,
                    sum.joint_count,
                );
                self.export_modal = ExportModalState::Closed;
            }
            Err(err) => {
                self.status_msg = format!("Export failed: {err}");
            }
        }
    }
}

struct StarterPick {
    slot: WardrobeSlot,
    category: Category,
    subtype: Option<&'static str>,
    hint: &'static str,
}

const STARTER_PICKS: &[StarterPick] = &[
    StarterPick {
        slot: WardrobeSlot::Hair,
        category: Category::Hair,
        subtype: Some("Normal"),
        hint: "PlayerHair00",
    },
    StarterPick {
        slot: WardrobeSlot::Tops,
        category: Category::Tops,
        subtype: Some("Top"),
        hint: "Tshirts",
    },
    StarterPick {
        slot: WardrobeSlot::Bottoms,
        category: Category::Bottoms,
        subtype: Some("Pants"),
        hint: "Half",
    },
    StarterPick {
        slot: WardrobeSlot::Shoes,
        category: Category::Shoes,
        subtype: None,
        hint: "Sneaker",
    },
];

fn seed_starter_outfit(catalog: &CatalogIndex) -> OutfitState {
    let mut outfit = OutfitState::default();
    if catalog.find_variant(&outfit.face.eye_id).is_none()
        && let Some(v) = find_preferred_variant(catalog, Category::Body, Some("Eye"), "")
    {
        outfit.face.eye_id.clone_from(&v.id);
    }
    if catalog.find_variant(&outfit.face.mouth_id).is_none()
        && let Some(v) = find_preferred_variant(catalog, Category::Body, Some("Mouth"), "")
    {
        outfit.face.mouth_id.clone_from(&v.id);
    }
    for pick in STARTER_PICKS {
        if let Some(var) = find_preferred_variant(catalog, pick.category, pick.subtype, pick.hint) {
            outfit.equip(pick.slot, var.id.clone());
        }
    }
    outfit
}

fn find_preferred_variant<'a>(
    catalog: &'a CatalogIndex,
    cat: Category,
    preferred_sub: Option<&str>,
    id_hint: &str,
) -> Option<&'a VariantItem> {
    if !id_hint.is_empty()
        && let Some(found) = catalog
            .groups
            .iter()
            .filter(|g| g.category == cat && preferred_sub.is_none_or(|s| g.subtype == s))
            .flat_map(|g| g.variants.iter())
            .find(|v| v.id.contains(id_hint))
    {
        return Some(found);
    }
    catalog
        .groups
        .iter()
        .find(|g| g.category == cat && preferred_sub.is_none_or(|s| g.subtype == s))
        .or_else(|| catalog.groups.iter().find(|g| g.category == cat))
        .and_then(|g| g.variants.first())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn studio_state_applies_body_and_wardrobe_variants() -> Result<(), acnh_i18n::I18nError> {
        let tr = Translator::new()?;
        let mut state = StudioState::new(PathBuf::from("/nonexistent"), tr);
        state.select_category(Category::Body);
        let eye_var = VariantItem {
            id: String::from("PlayerEyeBite00"),
            variant_key: String::from("0"),
            rel_dir: String::from("Player/Eye/PlayerEyeBite00.Nin_NX_NVN"),
            dae_file: None,
            kind: AssetKind::EyeTexture,
        };
        state.apply_variant(&eye_var);
        assert!(state.is_variant_active(Category::Body, "PlayerEyeBite00"));

        state.select_category(Category::Cap);
        let cap_var = VariantItem {
            id: String::from("CapHatAcorn0"),
            variant_key: String::from("0"),
            rel_dir: String::from("Cap/Hat/Acorn/CapHatAcorn0.Nin_NX_NVN"),
            dae_file: Some(String::from("CapHatAcorn0.dae")),
            kind: AssetKind::StandaloneMesh,
        };
        state.apply_variant(&cap_var);
        assert!(state.is_variant_active(Category::Cap, "CapHatAcorn0"));
        Ok(())
    }
}
