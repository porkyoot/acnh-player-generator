//! Pure rigged character scene composer merging `PlayerBody` with equipped wearables.

use std::collections::BTreeMap;

use acnh_core::{AnchorBone, SlotAnchor, TransformTweak};

pub use crate::body_filter::BodyFilter;
use crate::body_filter::{
    is_invisible_helper_submesh, reparent_face_joints_to_head, should_keep_body_submesh,
    shrink_occluded_body_vertices,
};
use crate::joint_merger::{
    SkeletonAcc, merge_attached_joints, merge_skinned_joints, transform_and_remap_vertices,
};
use crate::types::{JointNode, MaterialChannel, ParsedDae, Vertex};

/// A parsed wearable part ready to be merged onto `PlayerBody`.
#[derive(Debug, Clone)]
pub struct WearablePart {
    /// Namespace prefix for material bindings (e.g. `hair`, `cap`, `tops`).
    pub slot_prefix: String,
    /// Parsed `.dae` geometry, materials, and local joints.
    pub dae: ParsedDae,
    /// Calibrated bone anchor (`SkinnedRoot`, `Head`, or `RightHand`).
    pub anchor: SlotAnchor,
    /// User fine-tuning transform.
    pub tweak: TransformTweak,
}

/// A rigged mesh primitive inside the unified [`ComposedCharacter`].
#[derive(Debug, Clone, PartialEq)]
pub struct ComposedMesh {
    /// Display/export node name.
    pub name: String,
    /// Namespaced material key (`<slot_prefix>::<material_name>`).
    pub material_key: String,
    /// Original COLLADA material texture bindings.
    pub channel: MaterialChannel,
    /// Vertices rigged to [`ComposedCharacter::joints`].
    pub vertices: Vec<Vertex>,
    /// Triangle index buffer (`u32`).
    pub indices: Vec<u32>,
}

/// Unified rigged character scene ready for `wgpu` rendering and `.glb` export.
#[derive(Debug, Clone, PartialEq)]
pub struct ComposedCharacter {
    /// Unified topological skeleton (`PlayerBody` joints + auxiliary wearable bones).
    pub joints: Vec<JointNode>,
    /// Filtered body sub-meshes + transformed wearable sub-meshes.
    pub meshes: Vec<ComposedMesh>,
}

/// Merges `body` and `parts` into a single rigged [`ComposedCharacter`].
#[must_use]
pub fn compose_character(
    body: &ParsedDae,
    filter: BodyFilter,
    parts: &[WearablePart],
) -> ComposedCharacter {
    let mut joints = body.joints.clone();
    reparent_face_joints_to_head(&mut joints);
    let mut bone_index: BTreeMap<String, u16> = joints
        .iter()
        .enumerate()
        .filter_map(|(i, j)| u16::try_from(i).ok().map(|idx| (j.name.clone(), idx)))
        .collect();

    let mut meshes = Vec::new();
    for sub in &body.meshes {
        if should_keep_body_submesh(&sub.name, &sub.material_name, filter) {
            let channel = body
                .materials
                .get(&sub.material_name)
                .cloned()
                .unwrap_or_default();
            let vertices = shrink_occluded_body_vertices(&sub.name, &sub.vertices, filter);
            meshes.push(ComposedMesh {
                name: sub.name.clone(),
                material_key: format!("body::{}", sub.material_name),
                channel,
                vertices,
                indices: sub.indices.clone(),
            });
        }
    }

    let mut acc = SkeletonAcc {
        joints: &mut joints,
        bone_index: &mut bone_index,
    };
    for part in parts {
        append_wearable_part(part, &mut acc, &mut meshes);
    }

    ComposedCharacter { joints, meshes }
}

fn append_wearable_part(
    part: &WearablePart,
    acc: &mut SkeletonAcc<'_>,
    meshes: &mut Vec<ComposedMesh>,
) {
    let placement = part.anchor.placement_matrix(part.tweak);
    let remap = match part.anchor.bone {
        AnchorBone::SkinnedRoot => merge_skinned_joints(&part.dae.joints, acc),
        AnchorBone::Head | AnchorBone::RightHand => {
            let anchor_idx = acc
                .bone_index
                .get(part.anchor.bone.joint_name())
                .copied()
                .unwrap_or(0);
            merge_attached_joints(&part.dae.joints, anchor_idx, placement, acc)
        }
    };

    for sub in &part.dae.meshes {
        if is_invisible_helper_submesh(&sub.name, &sub.material_name) {
            continue;
        }
        let vertices = transform_and_remap_vertices(sub, placement, &remap);
        let channel = part
            .dae
            .materials
            .get(&sub.material_name)
            .cloned()
            .unwrap_or_default();
        meshes.push(ComposedMesh {
            name: format!("{}_{}", part.slot_prefix, sub.name),
            material_key: format!("{}::{}", part.slot_prefix, sub.material_name),
            channel,
            vertices,
            indices: sub.indices.clone(),
        });
    }
}

#[cfg(test)]
mod tests {
    use acnh_core::{Category, NoseStyle, calibrated_anchor};
    use glam::{Mat4, Vec3};

    use super::*;
    use crate::types::ParsedSubMesh;

    fn empty_sub(name: &str, mat: &str) -> ParsedSubMesh {
        ParsedSubMesh {
            name: String::from(name),
            material_name: String::from(mat),
            vertices: vec![],
            indices: vec![],
        }
    }

    fn simple_joint(name: &str, parent: Option<usize>, y: f32) -> JointNode {
        let world = Mat4::from_translation(Vec3::new(0.0, y, 0.0));
        JointNode {
            name: String::from(name),
            parent,
            local_matrix: world,
            world_matrix: world,
            inv_bind_matrix: world.inverse(),
        }
    }

    fn sample_hat_part() -> WearablePart {
        let v0 = Vertex {
            position: [0.0, 1.0, 0.0],
            normal: [0.0, 1.0, 0.0],
            uv: [0.0, 0.0],
            color: [1.0; 4],
            joints: [0; 4],
            weights: [1.0, 0.0, 0.0, 0.0],
        };
        WearablePart {
            slot_prefix: String::from("cap"),
            dae: ParsedDae {
                joints: vec![simple_joint("Root", None, 0.0)],
                materials: BTreeMap::new(),
                meshes: vec![
                    empty_sub("Body__mSoftmesh", "mSoftmesh"),
                    ParsedSubMesh {
                        name: String::from("Hat"),
                        material_name: String::from("mCap"),
                        vertices: vec![v0],
                        indices: vec![0, 0, 0],
                    },
                ],
            },
            anchor: calibrated_anchor(Category::Cap, "Hat"),
            tweak: TransformTweak::default(),
        }
    }

    #[test]
    fn compose_character_filters_paint_selects_nose_and_binds_head_accessories() {
        let body = ParsedDae {
            joints: vec![
                simple_joint("Root", None, 0.0),
                simple_joint("Head", Some(0), 8.957),
            ],
            materials: BTreeMap::new(),
            meshes: vec![
                empty_sub("Paint__mPaint", "mPaint"),
                empty_sub("Nose00__mNose", "mNose"),
                empty_sub("Nose01__mNose", "mNose"),
            ],
        };
        let out = compose_character(
            &body,
            BodyFilter {
                active_nose: Some(NoseStyle::Nose01),
                ..BodyFilter::default()
            },
            &[sample_hat_part()],
        );
        assert_eq!(out.meshes.len(), 2);
        assert_eq!(out.meshes[0].name, "Nose01__mNose");
        assert!((out.meshes[1].vertices[0].position[1] - 13.167).abs() < 1e-4);
        assert!((out.meshes[1].vertices[0].position[2] - -0.62).abs() < 1e-4);
        assert_eq!(out.meshes[1].vertices[0].joints[0], 1);
    }
}
