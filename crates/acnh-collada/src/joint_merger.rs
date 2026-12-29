//! Skeleton joint merging and auxiliary bone reparenting onto `PlayerBody`.

use std::collections::BTreeMap;

use glam::{Mat4, Vec3};

use crate::types::{JointNode, ParsedSubMesh, Vertex};

pub(crate) struct SkeletonAcc<'a> {
    pub joints: &'a mut Vec<JointNode>,
    pub bone_index: &'a mut BTreeMap<String, u16>,
}

/// Merges a skinned wearable's joint list into the unified character skeleton by joint name.
pub(crate) fn merge_skinned_joints(
    part_joints: &[JointNode],
    acc: &mut SkeletonAcc<'_>,
) -> Vec<u16> {
    let mut remap = Vec::with_capacity(part_joints.len());
    for j in part_joints {
        if let Some(&existing) = acc.bone_index.get(&j.name) {
            remap.push(existing);
        } else {
            let parent = j
                .parent
                .and_then(|p| remap.get(p).copied())
                .map(usize::from);
            let idx_u16 = u16::try_from(acc.joints.len()).unwrap_or(0);
            acc.joints.push(JointNode {
                name: j.name.clone(),
                parent,
                local_matrix: j.local_matrix,
                world_matrix: j.world_matrix,
                inv_bind_matrix: j.inv_bind_matrix,
            });
            acc.bone_index.insert(j.name.clone(), idx_u16);
            remap.push(idx_u16);
        }
    }
    remap
}

/// Reparents a head- or hand-attached wearable's bones under `anchor_idx` with `placement`.
pub(crate) fn merge_attached_joints(
    part_joints: &[JointNode],
    anchor_idx: u16,
    placement: Mat4,
    acc: &mut SkeletonAcc<'_>,
) -> Vec<u16> {
    if part_joints.len() <= 1 {
        return vec![anchor_idx; part_joints.len().max(1)];
    }
    let anchor_world = acc
        .joints
        .get(usize::from(anchor_idx))
        .map_or(Mat4::IDENTITY, |j| j.world_matrix);
    let mut remap = Vec::with_capacity(part_joints.len());

    for j in part_joints {
        if matches!(j.name.as_str(), "Root" | "Head" | "Mdl_Root" | "nw4f_root") {
            remap.push(anchor_idx);
            continue;
        }
        let parent_unified = j
            .parent
            .and_then(|p| remap.get(p).copied())
            .unwrap_or(anchor_idx);
        let parent_world = acc
            .joints
            .get(usize::from(parent_unified))
            .map_or(anchor_world, |pj| pj.world_matrix);
        let world_matrix = placement * j.world_matrix;
        let local_matrix = parent_world.inverse() * world_matrix;
        let idx_u16 = u16::try_from(acc.joints.len()).unwrap_or(anchor_idx);
        let scoped_name = if acc.bone_index.contains_key(&j.name) {
            format!("{}_{idx_u16}", j.name)
        } else {
            j.name.clone()
        };
        acc.joints.push(JointNode {
            name: scoped_name.clone(),
            parent: Some(usize::from(parent_unified)),
            local_matrix,
            world_matrix,
            inv_bind_matrix: world_matrix.inverse(),
        });
        acc.bone_index.insert(scoped_name, idx_u16);
        remap.push(idx_u16);
    }
    remap
}

/// Transforms vertex positions/normals by `placement` and remaps bone indices to unified joints.
pub(crate) fn transform_and_remap_vertices(
    sub: &ParsedSubMesh,
    placement: Mat4,
    remap: &[u16],
) -> Vec<Vertex> {
    sub.vertices
        .iter()
        .map(|v| {
            let p = placement.transform_point3(Vec3::from_array(v.position));
            let n = placement
                .transform_vector3(Vec3::from_array(v.normal))
                .normalize_or_zero();
            let joints = v
                .joints
                .map(|j| remap.get(usize::from(j)).copied().unwrap_or(0));
            Vertex {
                position: p.to_array(),
                normal: n.to_array(),
                uv: v.uv,
                color: v.color,
                joints,
                weights: v.weights,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;

    fn mk_joint(name: &str, parent: Option<usize>, y: f32) -> JointNode {
        let m = Mat4::from_translation(Vec3::new(0.0, y, 0.0));
        JointNode {
            name: String::from(name),
            parent,
            local_matrix: m,
            world_matrix: m,
            inv_bind_matrix: m.inverse(),
        }
    }

    #[test]
    fn merge_skinned_and_attached_joints_append_auxiliary_bones() {
        let mut joints = vec![mk_joint("Root", None, 0.0), mk_joint("Head", Some(0), 9.0)];
        let mut index = BTreeMap::from([(String::from("Root"), 0), (String::from("Head"), 1)]);
        let mut acc = SkeletonAcc {
            joints: &mut joints,
            bone_index: &mut index,
        };

        let bag = vec![
            mk_joint("Root", None, 0.0),
            mk_joint("Backpack", Some(0), 6.0),
        ];
        let remap_bag = merge_skinned_joints(&bag, &mut acc);
        assert_eq!(remap_bag, vec![0, 2]);
        assert_eq!(acc.joints[2].parent, Some(0));

        let hair = vec![
            mk_joint("Root", None, 0.0),
            mk_joint("Bangs_C", Some(0), 5.0),
        ];
        let placement = Mat4::from_translation(Vec3::new(0.0, 9.0, 0.0));
        let remap_hair = merge_attached_joints(&hair, 1, placement, &mut acc);
        assert_eq!(remap_hair, vec![1, 3]);
        assert_eq!(acc.joints[3].parent, Some(1));
        assert!((acc.joints[3].world_matrix.w_axis.y - 14.0).abs() < 1e-5);
        assert!((acc.joints[3].world_matrix.w_axis.w - 1.0).abs() < 1e-5);
        assert!((acc.joints[3].local_matrix.w_axis.y - 5.0).abs() < 1e-5);
        assert!((acc.joints[3].local_matrix.w_axis.w - 1.0).abs() < 1e-5);

        let sub = ParsedSubMesh {
            name: String::from("Hair"),
            material_name: String::from("mHair"),
            vertices: vec![Vertex {
                position: [1.0, 2.0, 3.0],
                normal: [0.0, 1.0, 0.0],
                uv: [0.0; 2],
                color: [1.0; 4],
                joints: [1, 0, 0, 0],
                weights: [1.0, 0.0, 0.0, 0.0],
            }],
            indices: vec![0],
        };
        let same = transform_and_remap_vertices(&sub, Mat4::IDENTITY, &remap_hair);
        assert_eq!(same[0].position, [1.0, 2.0, 3.0]);
        assert_eq!(same[0].joints[0], 3);
        let shifted = transform_and_remap_vertices(&sub, placement, &remap_hair);
        assert!((shifted[0].position[1] - 11.0).abs() < 1e-5);
    }
}
