//! Integration test parsing real `ACNH2.0` COLLADA models when the dump is present locally.

use std::error::Error;
use std::fs;
use std::path::Path;

use acnh_collada::{BodyFilter, WearablePart, compose_character, parse_dae};
use acnh_core::{Category, NoseStyle, TransformTweak, calibrated_anchor};

#[test]
fn parses_and_composes_real_acnh_dump_character_when_available() -> Result<(), Box<dyn Error>> {
    let body_path = Path::new("../../ACNH2.0/Player/Body/PlayerBody.Nin_NX_NVN/PlayerBody.dae");
    if !body_path.exists() {
        let mini = "<COLLADA><library_visual_scenes><visual_scene><node type=\"JOINT\" sid=\"Root\"/></visual_scene></library_visual_scenes></COLLADA>";
        let parsed = parse_dae(mini)?;
        assert_eq!(parsed.joints.len(), 1);
        return Ok(());
    }

    let body_xml = fs::read_to_string(body_path)?;
    let body = parse_dae(&body_xml)?;
    assert_eq!(body.joints.len(), 46);
    assert_eq!(body.meshes.len(), 11);

    let hair_xml =
        fs::read_to_string("../../ACNH2.0/Player/Hair/PlayerHair00.Nin_NX_NVN/PlayerHair00.dae")?;
    let bag_xml = fs::read_to_string(
        "../../ACNH2.0/Bag/Backpack/Bear/BagBackpackBear0.Nin_NX_NVN/BagBackpackBear0.dae",
    )?;

    let parts = vec![
        WearablePart {
            slot_prefix: String::from("hair"),
            dae: parse_dae(&hair_xml)?,
            anchor: calibrated_anchor(Category::Hair, "Normal"),
            tweak: TransformTweak::default(),
        },
        WearablePart {
            slot_prefix: String::from("bag"),
            dae: parse_dae(&bag_xml)?,
            anchor: calibrated_anchor(Category::Bag, "Backpack"),
            tweak: TransformTweak::default(),
        },
    ];

    let composed = compose_character(
        &body,
        BodyFilter {
            active_nose: Some(NoseStyle::Nose00),
            ..BodyFilter::default()
        },
        &parts,
    );
    assert_eq!(composed.meshes.len(), 10);
    assert!(composed.joints.len() > 46);
    for mesh in &composed.meshes {
        for v in &mesh.vertices {
            for &j in &v.joints {
                assert!(usize::from(j) < composed.joints.len());
            }
        }
    }
    Ok(())
}
