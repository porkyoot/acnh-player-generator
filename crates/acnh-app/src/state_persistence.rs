//! Session auto-persistence and named outfit preset actions for [`StudioState`].

use acnh_i18n::I18nKey;
use acnh_io::outfit_store::{default_outfit_store_path, load_outfit_library, save_outfit_library};

use crate::state::StudioState;
use crate::state_types::{ToggleFlag, validate_outfit_variants};

impl StudioState {
    /// Loads saved outfits from disk, restores the last active selection if valid, and enables auto-save.
    pub(crate) fn enable_session_persistence(&mut self) {
        let Some(path) = default_outfit_store_path() else {
            return;
        };
        let library = load_outfit_library(&path);
        if let Some(ref saved_current) = library.current
            && validate_outfit_variants(&self.catalog, saved_current).is_ok()
        {
            self.outfit = saved_current.clone();
            self.scene_dirty = ToggleFlag::On;
        }
        self.outfit_library = library;
        self.outfit_store_path = Some(path);
        self.auto_persist = ToggleFlag::On;
    }

    /// Auto-saves the active outfit selection to disk when interactive persistence is enabled.
    pub(crate) fn persist_current_selection(&mut self) {
        if !self.auto_persist.is_on() {
            return;
        }
        self.outfit_library.current = Some(self.outfit.clone());
        self.flush_outfit_library();
    }

    /// Saves the active outfit & pose under `preset_name_input` (or an auto-numbered name).
    pub(crate) fn save_named_preset(&mut self) {
        let raw = self.preset_name_input.trim();
        let name = if raw.is_empty() {
            fallback_preset_name(self.outfit_library.preset_count())
        } else {
            raw.to_owned()
        };
        if self
            .outfit_library
            .upsert_preset(&name, self.outfit.clone())
        {
            self.preset_name_input.clear();
            self.outfit_library.current = Some(self.outfit.clone());
            self.flush_outfit_library();
            self.status_msg = format!("{}: {name}", self.tr(I18nKey::PresetsSavedStatus));
        }
    }

    /// Loads a named preset into the active outfit & pose and marks the 3D scene dirty.
    pub(crate) fn load_named_preset(&mut self, name: &str) {
        if let Some(outfit) = self.outfit_library.find_preset_outfit(name).cloned() {
            self.outfit = outfit;
            self.scene_dirty = ToggleFlag::On;
            self.status_msg = format!("{}: {name}", self.tr(I18nKey::PresetsLoad));
        }
    }

    /// Deletes a named preset from the library and persists the updated file to disk.
    pub(crate) fn delete_named_preset(&mut self, name: &str) {
        if self.outfit_library.delete_preset(name) {
            self.flush_outfit_library();
            self.status_msg = format!("{}: {name}", self.tr(I18nKey::PresetsDelete));
        }
    }

    fn flush_outfit_library(&mut self) {
        let Some(ref path) = self.outfit_store_path else {
            return;
        };
        if let Err(err) = save_outfit_library(path, &self.outfit_library) {
            self.status_msg = format!("Save error: {err}");
        }
    }
}

fn fallback_preset_name(existing_count: usize) -> String {
    format!("Outfit {}", existing_count + 1)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use acnh_core::{CharacterPose, WardrobeSlot};
    use acnh_i18n::Translator;

    use super::*;

    #[test]
    fn preset_save_load_and_delete_mutate_active_outfit_and_disk_store()
    -> Result<(), acnh_i18n::I18nError> {
        let tr = Translator::new()?;
        let mut state = StudioState::new(PathBuf::from("/nonexistent"), tr);
        let tmp = std::env::temp_dir().join("acnh_wardrobe_state_persistence_test.json");
        state.outfit_store_path = Some(tmp.clone());
        state.auto_persist = ToggleFlag::On;

        state.outfit.pose = CharacterPose::Cheer;
        state
            .outfit
            .equip(WardrobeSlot::Cap, String::from("CapHatAcorn0"));
        state.preset_name_input = String::from("Festival");
        state.save_named_preset();
        assert_eq!(state.outfit_library.preset_count(), 1);
        assert_eq!(state.preset_name_input, "");

        state.outfit.pose = CharacterPose::TPose;
        state.outfit.unequip(WardrobeSlot::Cap);
        state.load_named_preset("Festival");
        assert_eq!(state.outfit.pose, CharacterPose::Cheer);
        assert!(state.outfit.slots.contains_key(&WardrobeSlot::Cap));

        state.delete_named_preset("Festival");
        assert_eq!(state.outfit_library.preset_count(), 0);
        assert_eq!(fallback_preset_name(0), "Outfit 1");
        let _cleanup = std::fs::remove_file(&tmp);
        Ok(())
    }
}
