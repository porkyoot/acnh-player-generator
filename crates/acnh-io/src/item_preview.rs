//! Single-item 3D geometry and material loader for dynamic lazy browser thumbnails.

use std::collections::BTreeMap;
use std::path::Path;

use acnh_collada::{BodyFilter, ComposedCharacter, ParsedDae, WearablePart, compose_character};
use acnh_core::{
    AnchorBone, AssetKind, CatalogIndex, FaceConfig, NoseStyle, OutfitState, SlotAnchor,
    TransformTweak, VariantItem, WardrobeSlot,
};

use crate::material_loader::{TextureLookup, load_mesh_material};
use crate::path_naming::{find_dae_in_dir, read_and_parse_dae};
use crate::types::{IoError, LoadedCharacter};

/// Loads a single standalone, paired, or socks 3D mesh and materials for thumbnail rendering.
///
/// Returns `Ok(None)` for 2D-only expression variants (`EyeTexture`, `MouthTexture`).
///
/// # Errors
///
/// Returns [`IoError`] if reading or parsing the `.dae` mesh or encoding textures fails.
pub fn load_variant_preview_mesh(
    dump_root: &Path,
    catalog: &CatalogIndex,
    variant: &VariantItem,
    face: &FaceConfig,
) -> Result<Option<LoadedCharacter>, IoError> {
    if matches!(variant.kind, AssetKind::SocksTexture) {
        let mut outfit = OutfitState {
            face: face.clone(),
            ..OutfitState::default()
        };
        outfit.equip(WardrobeSlot::Socks, variant.id.clone());
        return load_body_submesh_preview(dump_root, catalog, "Body__mSocks", &outfit);
    }
    let Some(mesh_rel) = resolve_preview_mesh_dir(catalog, variant) else {
        return Ok(None);
    };
    let mesh_dir = dump_root.join(mesh_rel);
    let Some(dae_path) = find_dae_in_dir(&mesh_dir) else {
        return Ok(None);
    };
    let dae = read_and_parse_dae(&dae_path)?;
    let scene = compose_preview_part(dae, &variant.rel_dir);
    if scene.meshes.is_empty() {
        return Ok(None);
    }

    let outfit = OutfitState {
        face: face.clone(),
        ..OutfitState::default()
    };
    let mut slot_tex_dirs = BTreeMap::new();
    slot_tex_dirs.insert(String::from("preview"), variant.rel_dir.clone());
    let mut slot_fallback_dirs = BTreeMap::new();
    if mesh_rel != variant.rel_dir {
        slot_fallback_dirs.insert(String::from("preview"), mesh_rel.to_owned());
    }
    let lookup = TextureLookup {
        dump_root,
        catalog,
        outfit: &outfit,
        slot_tex_dirs,
        slot_fallback_dirs,
    };
    let materials = load_preview_materials(&scene.meshes, &lookup)?;
    Ok(Some(LoadedCharacter { scene, materials }))
}

/// Loads a single `PlayerBody.dae` nose geometry (`Nose00..02`) for 3D thumbnail rendering.
///
/// # Errors
///
/// Returns [`IoError`] if `PlayerBody.dae` cannot be read/parsed or material packing fails.
pub fn load_nose_preview_mesh(
    dump_root: &Path,
    catalog: &CatalogIndex,
    nose: NoseStyle,
    face: &FaceConfig,
) -> Result<Option<LoadedCharacter>, IoError> {
    let mut preview_face = face.clone();
    preview_face.nose = nose;
    let outfit = OutfitState {
        face: preview_face,
        ..OutfitState::default()
    };
    load_body_submesh_preview(dump_root, catalog, nose.geometry_prefix(), &outfit)
}

fn load_body_submesh_preview(
    dump_root: &Path,
    catalog: &CatalogIndex,
    mesh_prefix: &str,
    outfit: &OutfitState,
) -> Result<Option<LoadedCharacter>, IoError> {
    let body_dae_path = dump_root
        .join(&catalog.player_body_dir)
        .join("PlayerBody.dae");
    if !body_dae_path.is_file() {
        return Ok(None);
    }
    let mut body = read_and_parse_dae(&body_dae_path)?;
    body.meshes.retain(|m| m.name.starts_with(mesh_prefix));
    if body.meshes.is_empty() {
        return Ok(None);
    }
    let scene = compose_character(
        &body,
        BodyFilter {
            active_nose: Some(outfit.face.nose),
            ..BodyFilter::default()
        },
        &[],
    );
    let lookup = TextureLookup {
        dump_root,
        catalog,
        outfit,
        slot_tex_dirs: BTreeMap::new(),
        slot_fallback_dirs: BTreeMap::new(),
    };
    let materials = load_preview_materials(&scene.meshes, &lookup)?;
    Ok(Some(LoadedCharacter { scene, materials }))
}

fn compose_preview_part(dae: ParsedDae, rel_dir: &str) -> ComposedCharacter {
    let upright_flip = rel_dir.starts_with("Tool/") || rel_dir.starts_with("Umbrella/");
    let part = WearablePart {
        slot_prefix: String::from("preview"),
        dae,
        anchor: SlotAnchor {
            bone: AnchorBone::SkinnedRoot,
            base_offset: [0.0; 3],
            base_rot_x_deg: if upright_flip { 180.0 } else { 0.0 },
        },
        tweak: TransformTweak::default(),
    };
    let empty_body = ParsedDae {
        joints: Vec::new(),
        materials: BTreeMap::new(),
        meshes: Vec::new(),
    };
    compose_character(&empty_body, BodyFilter::default(), &[part])
}

fn load_preview_materials(
    meshes: &[acnh_collada::ComposedMesh],
    lookup: &TextureLookup<'_>,
) -> Result<BTreeMap<String, crate::types::LoadedMaterial>, IoError> {
    let mut materials = BTreeMap::new();
    for mesh in meshes {
        if !materials.contains_key(&mesh.material_key) {
            let mat = load_mesh_material(mesh, lookup)?;
            materials.insert(mesh.material_key.clone(), mat);
        }
    }
    Ok(materials)
}

fn resolve_preview_mesh_dir<'a>(
    catalog: &'a CatalogIndex,
    variant: &'a VariantItem,
) -> Option<&'a str> {
    match &variant.kind {
        AssetKind::StandaloneMesh => Some(variant.rel_dir.as_str()),
        AssetKind::PairedTop { base_mesh } => catalog.top_meshes.get(base_mesh).map(String::as_str),
        AssetKind::PairedBottom { base_mesh } => {
            catalog.bottom_meshes.get(base_mesh).map(String::as_str)
        }
        AssetKind::PairedHandheld { base_mesh_dir } => Some(base_mesh_dir.as_str()),
        AssetKind::SocksTexture | AssetKind::EyeTexture | AssetKind::MouthTexture => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_preview_mesh_dir_maps_standalone_paired_and_2d_only_kinds() -> Result<(), IoError> {
        let mut catalog = CatalogIndex::default();
        catalog.top_meshes.insert(
            String::from("PlayerTopsTopTshirtsN"),
            String::from("Player/Tops/Top/Tshirts/N/PlayerTopsTopTshirtsN.Nin_NX_NVN"),
        );
        let eye = VariantItem {
            id: String::from("PlayerEye00"),
            variant_key: String::from("00"),
            rel_dir: String::from("Player/Eye/PlayerEye00.Nin_NX_NVN"),
            dae_file: None,
            kind: AssetKind::EyeTexture,
        };
        assert!(resolve_preview_mesh_dir(&catalog, &eye).is_none());
        assert!(
            load_variant_preview_mesh(
                Path::new("/nonexistent"),
                &catalog,
                &eye,
                &FaceConfig::default()
            )?
            .is_none()
        );

        let top = VariantItem {
            id: String::from("TopsTexTopTshirtsN0"),
            variant_key: String::from("0"),
            rel_dir: String::from("Tops/Tex/Top/Tshirts/N/TopsTexTopTshirtsN0.Nin_NX_NVN"),
            dae_file: None,
            kind: AssetKind::PairedTop {
                base_mesh: String::from("PlayerTopsTopTshirtsN"),
            },
        };
        assert_eq!(
            resolve_preview_mesh_dir(&catalog, &top),
            Some("Player/Tops/Top/Tshirts/N/PlayerTopsTopTshirtsN.Nin_NX_NVN")
        );
        Ok(())
    }
}
