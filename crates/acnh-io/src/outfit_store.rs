//! Persistent JSON storage for the active outfit selection and named outfit presets.

use std::fs;
use std::path::{Path, PathBuf};

use acnh_core::OutfitState;
use serde::{Deserialize, Serialize};

use crate::types::IoError;

const APP_CONFIG_DIR: &str = "acnh-wardrobe";
const STORE_FILENAME: &str = "saved_outfits.json";

/// A user-named saved outfit and pose preset.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct SavedOutfitPreset {
    /// Display name chosen by the user.
    name: String,
    /// Full character appearance, equipped slots, tweaks, and pose.
    outfit: OutfitState,
}

/// On-disk library holding the auto-persisted current selection and named outfit presets.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct OutfitLibrary {
    /// Last active outfit automatically restored on interactive startup.
    #[serde(default)]
    pub current: Option<OutfitState>,
    /// User-saved named outfit presets.
    #[serde(default)]
    presets: Vec<SavedOutfitPreset>,
}

impl OutfitLibrary {
    /// Returns the number of saved outfit presets.
    #[must_use]
    pub fn preset_count(&self) -> usize {
        self.presets.len()
    }

    /// Returns all saved preset names in storage order.
    #[must_use]
    pub fn preset_names(&self) -> Vec<String> {
        self.presets.iter().map(|p| p.name.clone()).collect()
    }

    /// Looks up a saved preset outfit by `name` (case-insensitive).
    #[must_use]
    pub fn find_preset_outfit(&self, name: &str) -> Option<&OutfitState> {
        self.presets
            .iter()
            .find(|p| p.name.eq_ignore_ascii_case(name))
            .map(|p| &p.outfit)
    }

    /// Inserts or updates a named preset (`name` is trimmed; returns `false` if empty).
    pub fn upsert_preset(&mut self, name: &str, outfit: OutfitState) -> bool {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return false;
        }
        if let Some(existing) = self
            .presets
            .iter_mut()
            .find(|p| p.name.eq_ignore_ascii_case(trimmed))
        {
            trimmed.clone_into(&mut existing.name);
            existing.outfit = outfit;
        } else {
            self.presets.push(SavedOutfitPreset {
                name: trimmed.to_owned(),
                outfit,
            });
        }
        true
    }

    /// Removes the preset matching `name` (case-insensitive) and returns whether one was removed.
    pub fn delete_preset(&mut self, name: &str) -> bool {
        let before = self.presets.len();
        self.presets.retain(|p| !p.name.eq_ignore_ascii_case(name));
        self.presets.len() < before
    }
}

/// Resolves the default user config path (`$XDG_CONFIG_HOME/acnh-wardrobe/saved_outfits.json`).
#[must_use]
pub fn default_outfit_store_path() -> Option<PathBuf> {
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME")
        && !xdg.trim().is_empty()
    {
        return Some(PathBuf::from(xdg).join(APP_CONFIG_DIR).join(STORE_FILENAME));
    }
    std::env::var("HOME")
        .ok()
        .filter(|h| !h.is_empty())
        .map(|h| {
            PathBuf::from(h)
                .join(".config")
                .join(APP_CONFIG_DIR)
                .join(STORE_FILENAME)
        })
}

/// Loads [`OutfitLibrary`] from `path`, returning an empty library if absent or invalid.
#[must_use]
pub fn load_outfit_library(path: &Path) -> OutfitLibrary {
    let Ok(raw) = fs::read_to_string(path) else {
        return OutfitLibrary::default();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

/// Persists `library` to `path` as pretty-printed JSON, creating parent folders if needed.
///
/// # Errors
///
/// Returns [`IoError`] if serialization or filesystem I/O fails.
pub fn save_outfit_library(path: &Path, library: &OutfitLibrary) -> Result<(), IoError> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|e| IoError::Disk {
            path: parent.display().to_string(),
            reason: e.to_string(),
        })?;
    }
    let json = serde_json::to_string_pretty(library).map_err(|e| IoError::Json(e.to_string()))?;
    fs::write(path, json).map_err(|e| IoError::Disk {
        path: path.display().to_string(),
        reason: e.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use acnh_core::{CharacterPose, WardrobeSlot};

    #[test]
    fn outfit_library_upserts_deletes_and_roundtrips_json_on_disk() -> Result<(), IoError> {
        let mut lib = OutfitLibrary::default();
        let mut outfit = OutfitState {
            pose: CharacterPose::Wave,
            ..OutfitState::default()
        };
        outfit.equip(WardrobeSlot::Cap, String::from("CapHatAcorn0"));

        assert!(!lib.upsert_preset("   ", outfit.clone()));
        assert!(lib.upsert_preset("Beach Day", outfit.clone()));
        assert_eq!(lib.presets.len(), 1);

        let mut updated = outfit.clone();
        updated.pose = CharacterPose::Cheer;
        assert!(lib.upsert_preset("beach day", updated.clone()));
        assert_eq!(lib.presets.len(), 1);
        assert_eq!(lib.presets[0].outfit.pose, CharacterPose::Cheer);

        lib.current = Some(outfit);
        let tmp_path = std::env::temp_dir().join("acnh_wardrobe_test_saved_outfits.json");
        save_outfit_library(&tmp_path, &lib)?;
        let reloaded = load_outfit_library(&tmp_path);
        assert_eq!(reloaded, lib);

        assert!(lib.delete_preset("Beach Day"));
        assert!(!lib.delete_preset("Beach Day"));
        let _cleanup = fs::remove_file(&tmp_path);
        Ok(())
    }
}
