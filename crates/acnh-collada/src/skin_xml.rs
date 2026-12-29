//! COLLADA `<library_controllers>` skin weight and inverse bind matrix parser.

use std::collections::BTreeMap;

use glam::Mat4;
use roxmltree::Node;

use crate::math_parse::{
    mat4_from_row_major, normalize_weights_4, parse_f32_list, parse_usize_list,
};
use crate::types::{ColladaError, JointNode};

type SkinInfluence = ([u16; 4], [f32; 4]);

pub(crate) type SkinWeightTable = BTreeMap<String, Vec<SkinInfluence>>;

struct SkinSources {
    joint_names: Vec<String>,
    ibms: Vec<Mat4>,
    weights: Vec<f32>,
}

struct ParsedSkinEntry {
    geo_id: String,
    influences: Vec<SkinInfluence>,
}

/// Parses `<library_controllers>` skin weights and updates joint inverse bind matrices.
///
/// # Errors
///
/// Returns [`ColladaError`] if numeric float/index arrays inside `<skin>` are malformed.
pub fn parse_controllers(
    root: Node<'_, '_>,
    joints: &mut [JointNode],
) -> Result<SkinWeightTable, ColladaError> {
    let joint_lookup: BTreeMap<String, u16> = joints
        .iter()
        .enumerate()
        .filter_map(|(i, j)| u16::try_from(i).ok().map(|idx| (j.name.clone(), idx)))
        .collect();

    let mut table = BTreeMap::new();
    for lib in root
        .children()
        .filter(|n| n.has_tag_name("library_controllers"))
    {
        for ctrl in lib.children().filter(|n| n.has_tag_name("controller")) {
            for skin in ctrl.children().filter(|n| n.has_tag_name("skin")) {
                if let Some(entry) = parse_single_skin(skin, joints, &joint_lookup)? {
                    table.insert(entry.geo_id, entry.influences);
                }
            }
        }
    }
    Ok(table)
}

fn parse_single_skin(
    skin: Node<'_, '_>,
    joints: &mut [JointNode],
    joint_lookup: &BTreeMap<String, u16>,
) -> Result<Option<ParsedSkinEntry>, ColladaError> {
    let Some(geo_id) = skin
        .attribute("source")
        .map(|s| s.trim_start_matches('#').to_owned())
    else {
        return Ok(None);
    };

    let sources = extract_skin_sources(skin)?;
    let remapped_joints: Vec<u16> = sources
        .joint_names
        .iter()
        .enumerate()
        .map(|(slot_idx, name)| {
            let resolved = joint_lookup.get(name).copied().unwrap_or(0);
            if let Some(&ibm) = sources.ibms.get(slot_idx)
                && let Some(jnode) = joints.get_mut(usize::from(resolved))
            {
                jnode.inv_bind_matrix = ibm;
            }
            resolved
        })
        .collect();

    let influences = parse_vertex_weights(skin, &remapped_joints, &sources.weights)?;
    Ok(Some(ParsedSkinEntry { geo_id, influences }))
}

fn extract_skin_sources(skin: Node<'_, '_>) -> Result<SkinSources, ColladaError> {
    let mut sources = SkinSources {
        joint_names: Vec::new(),
        ibms: Vec::new(),
        weights: Vec::new(),
    };
    for src in skin.children().filter(|n| n.has_tag_name("source")) {
        read_skin_source_node(src, &mut sources)?;
    }
    Ok(sources)
}

fn read_skin_source_node(src: Node<'_, '_>, sources: &mut SkinSources) -> Result<(), ColladaError> {
    if let Some(names_el) = src
        .children()
        .find(|n| n.has_tag_name("Name_array") || n.has_tag_name("IDREF_array"))
    {
        sources.joint_names = names_el
            .text()
            .unwrap_or("")
            .split_whitespace()
            .map(str::to_owned)
            .collect();
        return Ok(());
    }
    let Some(fa) = src.children().find(|n| n.has_tag_name("float_array")) else {
        return Ok(());
    };
    let floats = parse_f32_list(fa.text().unwrap_or(""))?;
    let id = src.attribute("id").unwrap_or("").to_ascii_lowercase();
    if id.contains("bind") || id.contains("inv") {
        for chunk in floats.as_chunks::<16>().0 {
            sources.ibms.push(mat4_from_row_major(chunk)?);
        }
    } else {
        sources.weights = floats;
    }
    Ok(())
}

fn parse_vertex_weights(
    skin: Node<'_, '_>,
    remapped_joints: &[u16],
    raw_weights: &[f32],
) -> Result<Vec<SkinInfluence>, ColladaError> {
    let Some(vw) = skin.children().find(|n| n.has_tag_name("vertex_weights")) else {
        return Ok(Vec::new());
    };
    let vcounts = vw
        .children()
        .find(|n| n.has_tag_name("vcount"))
        .and_then(|n| n.text())
        .map_or_else(|| Ok(Vec::new()), parse_usize_list)?;
    let v_indices = vw
        .children()
        .find(|n| n.has_tag_name("v"))
        .and_then(|n| n.text())
        .map_or_else(|| Ok(Vec::new()), parse_usize_list)?;

    let mut cursor = 0_usize;
    let mut out = Vec::with_capacity(vcounts.len());
    let mut scratch = Vec::new();

    for count in vcounts {
        scratch.clear();
        for _ in 0..count {
            let j_slot = v_indices.get(cursor).copied().unwrap_or(0);
            let w_slot = v_indices.get(cursor + 1).copied().unwrap_or(0);
            cursor += 2;
            let joint_idx = remapped_joints.get(j_slot).copied().unwrap_or(0);
            let weight = raw_weights.get(w_slot).copied().unwrap_or(0.0);
            scratch.push((joint_idx, weight));
        }
        out.push(normalize_weights_4(&scratch));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::skeleton_xml::parse_joint_tree;
    use roxmltree::Document;

    #[test]
    fn parse_controllers_maps_weights_to_skeleton_joints() -> Result<(), ColladaError> {
        let xml = r##"<COLLADA>
          <library_controllers>
            <controller id="c1"><skin source="#geo1">
              <source id="j"><Name_array count="2">Root Spine</Name_array></source>
              <source id="bind_poses"><float_array count="32">
                1 0 0 0 0 1 0 0 0 0 1 0 0 0 0 1
                1 0 0 0 0 1 0 -3 0 0 1 0 0 0 0 1
              </float_array></source>
              <source id="w"><float_array count="3">0.1 0.25 0.75</float_array></source>
              <vertex_weights count="1">
                <vcount>2</vcount>
                <v>0 1 1 2</v>
              </vertex_weights>
            </skin></controller>
            <controller id="c2"><skin source="#geo2">
              <source id="j2"><Name_array count="1">Spine</Name_array></source>
              <source id="inv_mat"><float_array count="16">
                1 0 0 0 0 1 0 -4 0 0 1 0 0 0 0 1
              </float_array></source>
            </skin></controller>
          </library_controllers>
          <library_visual_scenes><visual_scene>
            <node type="JOINT" sid="Root">
              <node type="JOINT" sid="Spine"><matrix>1 0 0 0 0 1 0 3 0 0 1 0 0 0 0 1</matrix></node>
            </node>
          </visual_scene></library_visual_scenes>
        </COLLADA>"##;
        let doc = Document::parse(xml).map_err(|e| ColladaError::XmlParse(e.to_string()))?;
        let mut joints = parse_joint_tree(doc.root_element())?;
        let table = parse_controllers(doc.root_element(), &mut joints)?;
        assert!((joints[1].inv_bind_matrix.w_axis.y - -4.0).abs() < 1e-6);
        let weights = table.get("geo1");
        assert!(weights.is_some());
        if let Some(w) = weights {
            assert_eq!(w[0].0[0], 1);
            assert!((w[0].1[0] - 0.75).abs() < 1e-6);
        }
        Ok(())
    }
}
