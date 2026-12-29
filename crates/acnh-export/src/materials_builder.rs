//! Material, sampler, texture, and embedded PNG deduplication for glTF 2.0 export.

use std::collections::BTreeMap;

use acnh_collada::WrapMode;

use crate::bin_packer::BinPacker;
use crate::schema::{Image, Material, PbrMetallicRoughness, Sampler, Texture, TextureRef};
use crate::types::{PreparedMaterial, gltf_wrap_code};

const FILTER_LINEAR: u32 = 9729;
const FILTER_LINEAR_MIPMAP_LINEAR: u32 = 9987;

#[derive(Default)]
pub(crate) struct MaterialRegistry {
    pub materials: Vec<Material>,
    pub textures: Vec<Texture>,
    pub images: Vec<Image>,
    pub samplers: Vec<Sampler>,
    by_key: BTreeMap<String, usize>,
}

impl MaterialRegistry {
    pub fn intern(
        &mut self,
        key: &str,
        prepared: Option<&PreparedMaterial>,
        packer: &mut BinPacker,
    ) -> usize {
        if let Some(&existing) = self.by_key.get(key) {
            return existing;
        }
        let mat = match prepared {
            Some(prep) => self.build_material(key, prep, packer),
            None => default_untextured_material(key),
        };
        let idx = self.materials.len();
        self.materials.push(mat);
        self.by_key.insert(key.to_owned(), idx);
        idx
    }

    fn build_material(
        &mut self,
        key: &str,
        prep: &PreparedMaterial,
        packer: &mut BinPacker,
    ) -> Material {
        let sampler_idx = self.intern_sampler(prep.wrap_s, prep.wrap_t);
        let base_color_texture = if prep.albedo_png.is_empty() {
            None
        } else {
            Some(self.push_png_texture(&prep.albedo_png, sampler_idx, packer))
        };
        let normal_texture = prep
            .normal_png
            .as_ref()
            .filter(|b| !b.is_empty())
            .map(|b| self.push_png_texture(b, sampler_idx, packer));
        let orm_texture = prep
            .orm_png
            .as_ref()
            .filter(|b| !b.is_empty())
            .map(|b| self.push_png_texture(b, sampler_idx, packer));

        Material {
            name: key.to_owned(),
            pbr: PbrMetallicRoughness {
                base_color_texture,
                metallic_roughness_texture: orm_texture,
                metallic_factor: if orm_texture.is_some() { 1.0 } else { 0.0 },
                roughness_factor: if orm_texture.is_some() { 1.0 } else { 0.85 },
            },
            normal_texture,
            occlusion_texture: orm_texture,
            alpha_mode: prep.alpha.gltf_mode(),
            alpha_cutoff: prep.alpha.cutoff(),
            double_sided: true,
        }
    }

    fn push_png_texture(
        &mut self,
        png_bytes: &[u8],
        sampler: usize,
        packer: &mut BinPacker,
    ) -> TextureRef {
        let buffer_view = packer.push_image_view(png_bytes);
        let source = self.images.len();
        self.images.push(Image {
            buffer_view,
            mime_type: "image/png",
        });
        let index = self.textures.len();
        self.textures.push(Texture { sampler, source });
        TextureRef { index }
    }

    fn intern_sampler(&mut self, wrap_s: WrapMode, wrap_t: WrapMode) -> usize {
        let ws = gltf_wrap_code(wrap_s);
        let wt = gltf_wrap_code(wrap_t);
        if let Some(pos) = self
            .samplers
            .iter()
            .position(|s| s.wrap_s == ws && s.wrap_t == wt)
        {
            return pos;
        }
        let idx = self.samplers.len();
        self.samplers.push(Sampler {
            mag_filter: FILTER_LINEAR,
            min_filter: FILTER_LINEAR_MIPMAP_LINEAR,
            wrap_s: ws,
            wrap_t: wt,
        });
        idx
    }
}

fn default_untextured_material(key: &str) -> Material {
    Material {
        name: key.to_owned(),
        pbr: PbrMetallicRoughness {
            base_color_texture: None,
            metallic_roughness_texture: None,
            metallic_factor: 0.0,
            roughness_factor: 0.85,
        },
        normal_texture: None,
        occlusion_texture: None,
        alpha_mode: "OPAQUE",
        alpha_cutoff: None,
        double_sided: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::AlphaKind;

    #[test]
    fn material_registry_deduplicates_keys_and_samplers() {
        let mut reg = MaterialRegistry::default();
        let mut packer = BinPacker::default();
        let prep = PreparedMaterial {
            albedo_png: vec![137, 80, 78, 71],
            normal_png: None,
            orm_png: Some(vec![137, 80, 78, 71]),
            alpha: AlphaKind::Mask,
            wrap_s: WrapMode::ClampToEdge,
            wrap_t: WrapMode::ClampToEdge,
        };
        let i0 = reg.intern("cap::mCap", Some(&prep), &mut packer);
        let i1 = reg.intern("cap::mCap", Some(&prep), &mut packer);
        assert_eq!(i0, i1);

        let prep_s = PreparedMaterial {
            wrap_t: WrapMode::Repeat,
            ..prep.clone()
        };
        let prep_t = PreparedMaterial {
            wrap_s: WrapMode::Repeat,
            ..prep.clone()
        };
        let is1 = reg.intern("cap::mCapS", Some(&prep_s), &mut packer);
        let it1 = reg.intern("cap::mCapT", Some(&prep_t), &mut packer);
        let is2 = reg.intern("cap::mCapS2", Some(&prep_s), &mut packer);

        assert_eq!(reg.materials.len(), 4);
        assert_eq!(reg.samplers.len(), 3);
        assert_eq!(reg.textures[0].sampler, 0);
        assert_eq!(reg.textures[2].sampler, 1);
        assert_eq!(reg.textures[4].sampler, 2);
        assert_eq!(reg.textures[6].sampler, 1);
        assert_ne!(is1, it1);
        assert_ne!(is1, is2);
        assert!(reg.materials[0].double_sided);
    }
}
