//! `PlayerBody.dae` sub-mesh filtering and clothing-occlusion inward vertex shrink.

use acnh_core::NoseStyle;

use crate::types::{JointNode, Vertex};

/// Sub-mesh visibility and clothing-occlusion shrink rules applied onto `PlayerBody.dae`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BodyFilter {
    /// Selected nose geometry (`Some(Nose00..02)`), or `None` when hidden by a nose-covering item.
    pub active_nose: Option<NoseStyle>,
    /// Shrink upper torso underwear vertices inward when a top is worn.
    pub shrink_upper_torso: bool,
    /// Shrink pelvis/hip underwear vertices inward when bottoms or one-piece outfits are worn.
    pub shrink_lower_pelvis: bool,
}

impl Default for BodyFilter {
    fn default() -> Self {
        Self {
            active_nose: Some(NoseStyle::Nose00),
            shrink_upper_torso: false,
            shrink_lower_pelvis: false,
        }
    }
}

/// Returns `true` when `sub` is an invisible engine helper mesh (`mPaint` or `mSoftmesh`).
#[must_use]
pub(crate) fn is_invisible_helper_submesh(name: &str, material_name: &str) -> bool {
    name.starts_with("Paint__")
        || name.contains("__mSoftmesh")
        || matches!(material_name, "mPaint" | "mSoftmesh")
}

/// Returns `true` when a `PlayerBody.dae` sub-mesh should be included for `filter`.
#[must_use]
pub(crate) fn should_keep_body_submesh(
    name: &str,
    material_name: &str,
    filter: BodyFilter,
) -> bool {
    if is_invisible_helper_submesh(name, material_name) {
        return false;
    }
    if name.starts_with("Nose0") {
        return filter
            .active_nose
            .is_some_and(|nose| name.starts_with(nose.geometry_prefix()));
    }
    true
}

/// Reparents `EarL`, `EarR`, and `Nose00..02` joints under `Head` so posing `Head` moves ears and nose.
pub(crate) fn reparent_face_joints_to_head(joints: &mut [JointNode]) {
    let Some(head_idx) = joints.iter().position(|j| j.name == "Head") else {
        return;
    };
    let head_world_inv = joints[head_idx].world_matrix.inverse();
    for joint in joints.iter_mut() {
        if matches!(
            joint.name.as_str(),
            "EarL" | "EarR" | "Nose00" | "Nose01" | "Nose02"
        ) {
            joint.parent = Some(head_idx);
            joint.local_matrix = head_world_inv * joint.world_matrix;
        }
    }
}

/// Offsets ACNH clothing-occluded torso/pelvis vertices inward along `-normal` using vertex color masks.
#[must_use]
pub(crate) fn shrink_occluded_body_vertices(
    mesh_name: &str,
    vertices: &[Vertex],
    filter: BodyFilter,
) -> Vec<Vertex> {
    if (!filter.shrink_upper_torso && !filter.shrink_lower_pelvis)
        || !matches!(mesh_name, "Body__mSkin" | "Body__mSocks")
    {
        return vertices.to_vec();
    }
    vertices
        .iter()
        .map(|v| {
            let lower_w = if filter.shrink_lower_pelvis {
                v.color[0]
            } else {
                0.0
            };
            let upper_w = if filter.shrink_upper_torso {
                v.color[1].max(v.color[2])
            } else {
                0.0
            };
            let shrink = lower_w.max(upper_w).clamp(0.0, 1.0) * 0.26;
            if shrink <= 1e-4 {
                return *v;
            }
            Vertex {
                position: [
                    v.position[0] - v.normal[0] * shrink,
                    v.position[1] - v.normal[1] * shrink,
                    v.position[2] - v.normal[2] * shrink,
                ],
                ..*v
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn body_filter_hides_softmesh_and_shrinks_masked_torso_vertices() {
        assert!(is_invisible_helper_submesh("Body__mSoftmesh", "mSoftmesh"));
        assert!(is_invisible_helper_submesh("Paint__mPaint", "mPaint"));
        assert!(!is_invisible_helper_submesh("Body__mSkin", "mSkin"));

        let v = Vertex {
            position: [0.0, 5.0, 2.0],
            normal: [0.0, 0.0, 1.0],
            uv: [0.0, 0.0],
            color: [1.0, 0.0, 0.0, 1.0],
            joints: [0; 4],
            weights: [1.0, 0.0, 0.0, 0.0],
        };
        let shrunk = shrink_occluded_body_vertices(
            "Body__mSkin",
            &[v],
            BodyFilter {
                active_nose: Some(NoseStyle::Nose00),
                shrink_upper_torso: false,
                shrink_lower_pelvis: true,
            },
        );
        assert!((shrunk[0].position[2] - 1.74).abs() < 1e-4);
        assert!(!should_keep_body_submesh(
            "Nose00__mNose",
            "mNose",
            BodyFilter {
                active_nose: None,
                ..BodyFilter::default()
            }
        ));
    }

    #[test]
    fn reparent_face_joints_moves_nose_under_head() {
        let mut joints = vec![
            JointNode {
                name: String::from("Mdl_Root"),
                parent: None,
                local_matrix: glam::Mat4::IDENTITY,
                world_matrix: glam::Mat4::IDENTITY,
                inv_bind_matrix: glam::Mat4::IDENTITY,
            },
            JointNode {
                name: String::from("Head"),
                parent: Some(0),
                local_matrix: glam::Mat4::from_translation(glam::Vec3::new(0.0, 9.0, 0.0)),
                world_matrix: glam::Mat4::from_translation(glam::Vec3::new(0.0, 9.0, 0.0)),
                inv_bind_matrix: glam::Mat4::from_translation(glam::Vec3::new(0.0, -9.0, 0.0)),
            },
            JointNode {
                name: String::from("Nose00"),
                parent: Some(0),
                local_matrix: glam::Mat4::from_translation(glam::Vec3::new(0.0, 11.0, 2.0)),
                world_matrix: glam::Mat4::from_translation(glam::Vec3::new(0.0, 11.0, 2.0)),
                inv_bind_matrix: glam::Mat4::from_translation(glam::Vec3::new(0.0, -11.0, -2.0)),
            },
        ];
        reparent_face_joints_to_head(&mut joints);
        assert_eq!(joints[2].parent, Some(1));
        assert!((joints[2].local_matrix.w_axis.y - 2.0).abs() < 1e-4);
    }
}
