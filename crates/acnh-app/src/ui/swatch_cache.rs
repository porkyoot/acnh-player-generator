//! Lazy frame-budgeted and disk-persisted dominant colorway RGB swatch cache.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::Path;

use acnh_core::VariantItem;
use acnh_io::swatch_sampler::sample_variant_swatch_rgb;
use acnh_io::thumb_disk_cache::{read_swatch_cache, write_swatch_cache};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum CachePhase {
    #[default]
    Unloaded,
    Clean,
    Dirty,
}

/// Lazily samples and caches dominant sRGB `[r, g, b]` swatches per wearable variant ID.
#[derive(Default)]
pub(crate) struct SwatchCache {
    colors: BTreeMap<String, [u8; 3]>,
    missing: BTreeSet<String>,
    pending: VecDeque<VariantItem>,
    queued: BTreeSet<String>,
    phase: CachePhase,
}

impl SwatchCache {
    /// Clears cached swatches when switching dump directories.
    pub(crate) fn clear(&mut self) {
        self.colors.clear();
        self.missing.clear();
        self.pending.clear();
        self.queued.clear();
        self.phase = CachePhase::Clean;
    }

    /// Returns `true` when lazy colorway swatch sampling is still queued.
    #[must_use]
    pub(crate) fn has_pending(&self) -> bool {
        !self.pending.is_empty()
    }

    /// Returns a cached dominant `[r, g, b]` swatch or lazily enqueues `variant` for sampling.
    pub(crate) fn get_or_queue(&mut self, variant: &VariantItem) -> Option<[u8; 3]> {
        self.ensure_disk_loaded();
        if let Some(&rgb) = self.colors.get(&variant.id) {
            return Some(rgb);
        }
        if !self.missing.contains(&variant.id) && self.queued.insert(variant.id.clone()) {
            self.pending.push_back(variant.clone());
        }
        None
    }

    /// Samples up to `budget` queued variant swatches from disk textures and persists new entries.
    pub(crate) fn drain_pending(&mut self, dump_root: &Path, budget: usize) {
        self.ensure_disk_loaded();
        let mut added = false;
        for _ in 0..budget {
            let Some(variant) = self.pending.pop_front() else {
                break;
            };
            added |= self.sample_single(dump_root, variant);
        }
        if added {
            self.phase = CachePhase::Dirty;
        }
        if self.phase == CachePhase::Dirty
            && self.pending.is_empty()
            && write_swatch_cache(&self.colors).is_ok()
        {
            self.phase = CachePhase::Clean;
        }
    }

    fn ensure_disk_loaded(&mut self) {
        if self.phase == CachePhase::Unloaded {
            self.colors = read_swatch_cache();
            self.phase = CachePhase::Clean;
        }
    }

    fn sample_single(&mut self, dump_root: &Path, variant: VariantItem) -> bool {
        self.queued.remove(&variant.id);
        if self.colors.contains_key(&variant.id) || self.missing.contains(&variant.id) {
            return false;
        }
        if let Some(rgb) = sample_variant_swatch_rgb(dump_root, &variant) {
            self.colors.insert(variant.id, rgb);
            true
        } else {
            self.missing.insert(variant.id);
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use acnh_core::AssetKind;

    #[test]
    fn swatch_cache_queues_deduplicates_and_records_missing_variants() {
        let var = VariantItem {
            id: String::from("__acnh_missing_swatch_item"),
            variant_key: String::from("0"),
            rel_dir: String::from("Missing/Missing0.Nin_NX_NVN"),
            dae_file: None,
            kind: AssetKind::StandaloneMesh,
        };
        let mut cache = SwatchCache {
            phase: CachePhase::Clean,
            ..SwatchCache::default()
        };
        assert!(!cache.has_pending());
        assert!(cache.get_or_queue(&var).is_none());
        assert!(cache.get_or_queue(&var).is_none());
        assert_eq!(cache.pending.len(), 1);
        cache.drain_pending(Path::new("/nonexistent"), 4);
        assert!(!cache.has_pending());
        assert!(cache.missing.contains(&var.id));
        cache.clear();
        assert!(cache.missing.is_empty());
    }
}
