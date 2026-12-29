//! End-to-end integration test scanning real `ACNH2.0/` and exporting a full rigged `.glb`.

use std::collections::BTreeMap;
use std::error::Error;
use std::path::Path;

use acnh_core::{CatalogIndex, Category, OutfitState, WardrobeSlot};
use acnh_export::encode_rigged_glb;
use acnh_io::{load_composed_outfit, scan_dump};

fn equip_first_of_each_slot(catalog: &CatalogIndex) -> OutfitState {
    let mut outfit = OutfitState::default();
    for &slot in &[
        WardrobeSlot::Hair,
        WardrobeSlot::Cap,
        WardrobeSlot::Accessory,
        WardrobeSlot::Tops,
        WardrobeSlot::Bottoms,
        WardrobeSlot::Socks,
        WardrobeSlot::Shoes,
        WardrobeSlot::Bag,
    ] {
        let cat = slot.to_category();
        if let Some(first_group) = catalog.groups.iter().find(|g| g.category == cat)
            && let Some(first_var) = first_group.variants.first()
        {
            outfit.equip(slot, first_var.id.clone());
        }
    }
    if let Some(eye_group) = catalog
        .groups
        .iter()
        .find(|g| g.category == Category::Body && g.subtype == "Eye")
        && let Some(v) = eye_group.variants.first()
    {
        outfit.face.eye_id.clone_from(&v.id);
    }
    outfit
}

#[test]
fn scans_real_acnh_dump_and_encodes_full_wardrobe_glb() -> Result<(), Box<dyn Error>> {
    let dump_root = Path::new("../../ACNH2.0");
    if !dump_root
        .join("Player/Body/PlayerBody.Nin_NX_NVN/PlayerBody.dae")
        .is_file()
    {
        assert!(scan_dump(Path::new("/nonexistent")).is_err());
        return Ok(());
    }

    let catalog = scan_dump(dump_root)?;
    assert!(catalog.groups.len() > 500);
    assert_eq!(catalog.bottom_meshes.len(), 7);
    assert!(catalog.top_meshes.len() >= 70);

    let outfit = equip_first_of_each_slot(&catalog);
    let loaded = load_composed_outfit(dump_root, &catalog, &outfit)?;
    let prepared: BTreeMap<_, _> = loaded
        .materials
        .into_iter()
        .map(|(k, v)| (k, v.prepared))
        .collect();
    let summary = encode_rigged_glb(&loaded.scene, &prepared)?;
    assert!(summary.triangle_count > 1000);
    assert!(summary.joint_count >= 46);

    let gltf = gltf::Gltf::from_slice(&summary.glb_bytes)?;
    assert_eq!(gltf.skins().count(), 1);
    assert!(gltf.images().count() >= 5);
    Ok(())
}
