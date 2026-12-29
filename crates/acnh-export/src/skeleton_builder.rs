//! Skeleton joint node and glTF `Skin` builder.

use acnh_collada::JointNode;
use glam::Mat4;

use crate::bin_packer::BinPacker;
use crate::schema::{Node, Skin};

pub(crate) struct SkeletonGraph {
    pub nodes: Vec<Node>,
    pub root_nodes: Vec<usize>,
    pub skin: Option<Skin>,
}

struct NodeTrs {
    scale: [f32; 3],
    rotation: [f32; 4],
    translation: [f32; 3],
}

pub(crate) fn build_skeleton_nodes(joints: &[JointNode], packer: &mut BinPacker) -> SkeletonGraph {
    if joints.is_empty() {
        return SkeletonGraph {
            nodes: Vec::new(),
            root_nodes: Vec::new(),
            skin: None,
        };
    }
    let mut nodes: Vec<Node> = joints
        .iter()
        .map(|j| {
            let trs = decompose_trs(j.local_matrix);
            Node {
                name: j.name.clone(),
                translation: Some(trs.translation),
                rotation: Some(trs.rotation),
                scale: Some(trs.scale),
                ..Node::default()
            }
        })
        .collect();

    let mut root_nodes = Vec::new();
    for (idx, j) in joints.iter().enumerate() {
        if let Some(parent_idx) = j.parent
            && let Some(parent_node) = nodes.get_mut(parent_idx)
        {
            parent_node.children.push(idx);
        } else {
            root_nodes.push(idx);
        }
    }

    let ibms: Vec<Mat4> = joints.iter().map(|j| j.inv_bind_matrix).collect();
    let ibm_acc = packer.push_mat4_ibms(&ibms);
    let skin = Skin {
        name: "PlayerArmature",
        inverse_bind_matrices: ibm_acc,
        joints: (0..joints.len()).collect(),
    };
    SkeletonGraph {
        nodes,
        root_nodes,
        skin: Some(skin),
    }
}

fn decompose_trs(matrix: Mat4) -> NodeTrs {
    let parts = matrix.to_scale_rotation_translation();
    let q = parts.1.normalize();
    NodeTrs {
        scale: parts.0.to_array(),
        rotation: [q.x, q.y, q.z, q.w],
        translation: parts.2.to_array(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;

    #[test]
    fn build_skeleton_nodes_handles_empty_and_hierarchical_joints() {
        let mut packer = BinPacker::default();
        let empty = build_skeleton_nodes(&[], &mut packer);
        assert!(empty.skin.is_none());

        let m = Mat4::from_translation(Vec3::new(1.0, 2.0, 3.0));
        let joints = vec![
            JointNode {
                name: String::from("Root"),
                parent: None,
                local_matrix: Mat4::IDENTITY,
                world_matrix: Mat4::IDENTITY,
                inv_bind_matrix: Mat4::IDENTITY,
            },
            JointNode {
                name: String::from("Head"),
                parent: Some(0),
                local_matrix: m,
                world_matrix: m,
                inv_bind_matrix: m.inverse(),
            },
        ];
        let graph = build_skeleton_nodes(&joints, &mut packer);
        assert_eq!(graph.root_nodes, vec![0]);
        assert_eq!(graph.nodes[0].children, vec![1]);
        assert!(graph.skin.is_some());
    }
}
