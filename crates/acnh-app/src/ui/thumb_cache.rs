//! Lazy GPU-rendered and disk-cached `egui` thumbnail cache for wardrobe item cards.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::f32::consts::PI;

use acnh_core::{CheekStyle, NoseStyle, VariantItem};
use acnh_io::item_preview::{load_nose_preview_mesh, load_variant_preview_mesh};
use acnh_io::thumb_disk_cache::{cache_key_for_variant, read_cached_thumb, write_cached_thumb};
use acnh_io::thumbnail::load_cheek_thumbnail;
use acnh_io::{RgbaSurface, load_variant_thumbnail};
use acnh_tokens::THUMB_SIZE_PX;
use egui::{ColorImage, Context, TextureHandle, TextureOptions};

use crate::gpu::thumb_renderer::{ThumbGpuRenderer, ThumbItemArgs};
use crate::state::StudioState;
use crate::theme_adapter::ThemeMode;
use crate::ui::swatch_cache::SwatchCache;

/// GPU and `egui` handles passed to [`ThumbnailCache::drain_pending`].
pub(crate) struct ThumbRenderEnv<'a> {
    pub device: &'a wgpu::Device,
    pub queue: &'a wgpu::Queue,
    pub renderer: &'a ThumbGpuRenderer,
    pub egui_ctx: &'a Context,
}

enum ThumbJob {
    Variant(VariantItem),
    Nose(NoseStyle),
    Cheek(CheekStyle),
}

/// Two-tier (RAM + disk PNG) lazy 3D/2D thumbnail cache draining a fixed budget per frame.
#[derive(Default)]
pub(crate) struct ThumbnailCache {
    textures: BTreeMap<String, TextureHandle>,
    failed: BTreeSet<String>,
    pending: VecDeque<(String, ThumbJob)>,
    queued: BTreeSet<String>,
    swatches: SwatchCache,
    last_theme: ThemeMode,
}

impl ThumbnailCache {
    /// Clears cached GPU handles and pending requests when switching dump folders.
    pub(crate) fn clear(&mut self) {
        self.textures.clear();
        self.failed.clear();
        self.pending.clear();
        self.queued.clear();
        self.swatches.clear();
    }

    /// Returns `true` while lazy thumbnails or swatches remain queued for rendering.
    #[must_use]
    pub(crate) fn has_pending(&self) -> bool {
        !self.pending.is_empty() || self.swatches.has_pending()
    }

    /// Returns a cached dominant `[r, g, b]` colorway swatch or lazily enqueues sampling.
    pub(crate) fn get_or_queue_swatch(&mut self, variant: &VariantItem) -> Option<[u8; 3]> {
        self.swatches.get_or_queue(variant)
    }

    /// Returns a cached GPU texture or lazily enqueues `variant` for 3D rendering on the next tick.
    pub(crate) fn get_or_queue(
        &mut self,
        hair_color_idx: usize,
        variant: &VariantItem,
    ) -> Option<&TextureHandle> {
        let key = cache_key_for_variant(variant, hair_color_idx);
        self.get_or_queue_job(key, || ThumbJob::Variant(variant.clone()))
    }

    /// Returns a cached 3D nose thumbnail or lazily enqueues it for `(nose, skin_tone_idx)`.
    pub(crate) fn get_or_queue_nose(
        &mut self,
        nose: NoseStyle,
        skin_tone_idx: usize,
    ) -> Option<&TextureHandle> {
        let key = format!("__nose_{}_s{skin_tone_idx}", nose.geometry_prefix());
        self.get_or_queue_job(key, || ThumbJob::Nose(nose))
    }

    /// Returns a cached 2D cheek blush thumbnail or lazily enqueues it for `(cheek, skin_tone_idx)`.
    pub(crate) fn get_or_queue_cheek(
        &mut self,
        cheek: CheekStyle,
        skin_tone_idx: usize,
    ) -> Option<&TextureHandle> {
        let idx = cheek.texture_index()?;
        let key = format!("__cheek_{idx}_s{skin_tone_idx}");
        self.get_or_queue_job(key, || ThumbJob::Cheek(cheek))
    }

    fn get_or_queue_job(
        &mut self,
        key: String,
        make_job: impl FnOnce() -> ThumbJob,
    ) -> Option<&TextureHandle> {
        if self.textures.contains_key(&key) {
            return self.textures.get(&key);
        }
        if !self.failed.contains(&key) && self.queued.insert(key.clone()) {
            self.pending.push_back((key, make_job()));
        }
        None
    }

    /// Processes up to `budget` queued thumbnails (disk cache hit -> lazy 3D GPU render -> 2D fallback).
    pub(crate) fn drain_pending(
        &mut self,
        env: &ThumbRenderEnv<'_>,
        state: &StudioState,
        budget: usize,
    ) {
        if self.last_theme != state.theme_mode {
            self.textures.clear();
            self.failed.clear();
            self.pending.clear();
            self.queued.clear();
            self.last_theme = state.theme_mode;
        }
        self.swatches
            .drain_pending(&state.dump_root, budget.saturating_mul(8));
        for _ in 0..budget {
            let Some((key, job)) = self.pending.pop_front() else {
                break;
            };
            self.queued.remove(&key);
            if self.textures.contains_key(&key) || self.failed.contains(&key) {
                continue;
            }
            if let Some(surface) = resolve_or_render_job(&key, &job, env, state) {
                let handle = upload_egui_thumb(env.egui_ctx, &key, &surface);
                self.textures.insert(key, handle);
            } else {
                self.failed.insert(key);
            }
        }
    }
}

fn resolve_or_render_job(
    cache_key: &str,
    job: &ThumbJob,
    env: &ThumbRenderEnv<'_>,
    state: &StudioState,
) -> Option<RgbaSurface> {
    let themed_key = themed_thumb_cache_key(cache_key, state.theme_mode);
    if let Some(cached) = read_cached_thumb(&themed_key) {
        return Some(cached);
    }
    let rendered = match job {
        ThumbJob::Variant(variant) => render_variant_thumb(variant, env, state),
        ThumbJob::Nose(nose) => {
            load_nose_preview_mesh(&state.dump_root, &state.catalog, *nose, &state.outfit.face)
                .ok()
                .flatten()
                .and_then(|loaded| {
                    env.renderer
                        .render_item(&ThumbItemArgs {
                            device: env.device,
                            queue: env.queue,
                            loaded: &loaded,
                            yaw_rad: 0.35,
                            theme_mode: state.theme_mode,
                        })
                        .ok()
                })
        }
        ThumbJob::Cheek(cheek) => Some(load_cheek_thumbnail(
            &state.dump_root,
            &state.catalog.player_body_dir,
            *cheek,
            state.outfit.face.skin_rgb,
        )),
    }?;
    if write_cached_thumb(&themed_key, &rendered).is_err() {
        return Some(rendered);
    }
    Some(rendered)
}

fn themed_thumb_cache_key(base_key: &str, mode: ThemeMode) -> String {
    match mode {
        ThemeMode::Light => base_key.to_owned(),
        ThemeMode::Dark => format!("{base_key}_dark"),
    }
}

fn render_variant_thumb(
    variant: &VariantItem,
    env: &ThumbRenderEnv<'_>,
    state: &StudioState,
) -> Option<RgbaSurface> {
    match load_variant_preview_mesh(
        &state.dump_root,
        &state.catalog,
        variant,
        &state.outfit.face,
    ) {
        Ok(Some(loaded)) => env
            .renderer
            .render_item(&ThumbItemArgs {
                device: env.device,
                queue: env.queue,
                loaded: &loaded,
                yaw_rad: preview_yaw_for_variant(variant),
                theme_mode: state.theme_mode,
            })
            .ok(),
        Ok(None) | Err(_) => load_variant_thumbnail(&state.dump_root, variant, THUMB_SIZE_PX).ok(),
    }
}

fn upload_egui_thumb(ctx: &Context, key: &str, surf: &RgbaSurface) -> TextureHandle {
    let size = [
        usize::try_from(surf.width).unwrap_or(96),
        usize::try_from(surf.height).unwrap_or(96),
    ];
    let img = ColorImage::from_rgba_unmultiplied(size, &surf.rgba);
    ctx.load_texture(key.to_owned(), img, TextureOptions::LINEAR)
}

fn preview_yaw_for_variant(variant: &VariantItem) -> f32 {
    if variant.rel_dir.starts_with("Bag/") {
        PI - 0.38
    } else if variant.rel_dir.starts_with("Shoes/") || variant.rel_dir.starts_with("Socks/") {
        0.50
    } else {
        0.38
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use acnh_core::AssetKind;

    #[test]
    fn thumbnail_cache_queues_lazily_deduplicates_and_selects_bag_rear_angle() {
        let var = VariantItem {
            id: String::from("BagBackpackBear0"),
            variant_key: String::from("0"),
            rel_dir: String::from("Bag/Backpack/Bear/BagBackpackBear0.Nin_NX_NVN"),
            dae_file: Some(String::from("BagBackpackBear0.dae")),
            kind: AssetKind::StandaloneMesh,
        };
        assert!(preview_yaw_for_variant(&var) > 2.5);

        let mut cache = ThumbnailCache::default();
        assert!(!cache.has_pending());
        assert!(cache.get_or_queue(1, &var).is_none());
        assert!(cache.has_pending());
        assert!(cache.get_or_queue(1, &var).is_none());
        assert_eq!(cache.pending.len(), 1);
        cache.clear();
        assert!(!cache.has_pending());
    }
}
