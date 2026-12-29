//! Forward-kinematics skeletal pose evaluator and CPU linear-blend skinning.

use acnh_core::CharacterPose;
use glam::{EulerRot, Mat4, Quat, Vec3};

use crate::types::{JointNode, Vertex};

/// Applies `pose` world-space joint rotations to `joints` in place, keeping `inv_bind_matrix` intact.
///
/// Because `local_matrix` holds the posed local transform while `inv_bind_matrix` remains the
/// bind-pose inverse, both glTF 2.0 `.glb` export and [`compute_skin_matrices`] reflect the
/// identical skeletal pose.
pub fn apply_pose_to_joints(joints: &mut [JointNode], pose: CharacterPose) {
    let rots = pose.bone_rotations();
    if rots.is_empty() || joints.is_empty() {
        return;
    }

    let bind_rots: Vec<Quat> = joints.iter().map(joint_bind_rotation).collect();

    for (joint, &bind_rot) in joints.iter_mut().zip(&bind_rots) {
        if let Some(entry) = rots.iter().find(|r| r.bone == joint.name) {
            let q_world = Quat::from_euler(
                EulerRot::XYZ,
                entry.euler_deg[0].to_radians(),
                entry.euler_deg[1].to_radians(),
                entry.euler_deg[2].to_radians(),
            );
            let q_local = (bind_rot.inverse() * q_world * bind_rot).normalize();
            joint.local_matrix *= Mat4::from_quat(q_local);
        }
    }

    recompute_world_matrices(joints);
}

/// Computes linear-blend skinning matrices (`world_matrix * inv_bind_matrix`) for every joint.
#[must_use]
pub fn compute_skin_matrices(joints: &[JointNode]) -> Vec<Mat4> {
    joints
        .iter()
        .map(|j| j.world_matrix * j.inv_bind_matrix)
        .collect()
}

/// Evaluates linear-blend skinning for a single [`Vertex`], returning posed `(position, normal)`.
#[must_use]
pub fn skin_vertex(vertex: &Vertex, skin_mats: &[Mat4]) -> ([f32; 3], [f32; 3]) {
    if skin_mats.is_empty() {
        return (vertex.position, vertex.normal);
    }
    let pos = Vec3::from(vertex.position);
    let nrm = Vec3::from(vertex.normal);
    let mut out_pos = Vec3::ZERO;
    let mut out_nrm = Vec3::ZERO;
    let mut w_sum = 0.0_f32;

    for lane in 0..4 {
        let weight = vertex.weights[lane];
        if weight <= 1e-6 {
            continue;
        }
        let idx = usize::from(vertex.joints[lane]);
        let mat = skin_mats.get(idx).copied().unwrap_or(Mat4::IDENTITY);
        out_pos += mat.transform_point3(pos) * weight;
        out_nrm += mat.transform_vector3(nrm) * weight;
        w_sum += weight;
    }

    if w_sum <= 1e-6 {
        return (vertex.position, vertex.normal);
    }
    let inv_w = 1.0 / w_sum;
    let final_pos = out_pos * inv_w;
    let final_nrm = out_nrm.try_normalize().unwrap_or(nrm);
    (final_pos.to_array(), final_nrm.to_array())
}

fn joint_bind_rotation(joint: &JointNode) -> Quat {
    let (_, rot, _) = joint.world_matrix.to_scale_rotation_translation();
    rot.normalize()
}

fn recompute_world_matrices(joints: &mut [JointNode]) {
    let mut resolved = vec![false; joints.len()];
    for _pass in 0..joints.len() {
        if !resolve_world_pass(joints, &mut resolved) {
            break;
        }
    }
}

fn resolve_world_pass(joints: &mut [JointNode], resolved: &mut [bool]) -> bool {
    let mut progressed = false;
    for idx in 0..joints.len() {
        if !resolved[idx] && try_resolve_joint_world(joints, resolved, idx) {
            resolved[idx] = true;
            progressed = true;
        }
    }
    progressed
}

fn try_resolve_joint_world(joints: &mut [JointNode], resolved: &[bool], idx: usize) -> bool {
    match joints[idx].parent {
        None => {
            joints[idx].world_matrix = joints[idx].local_matrix;
            true
        }
        Some(p) if p < joints.len() && resolved[p] => {
            joints[idx].world_matrix = joints[p].world_matrix * joints[idx].local_matrix;
            true
        }
        Some(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apply_pose_and_skin_vertex_rotate_arm_around_world_pivot_preserving_ibm() {
        let arm_rot = Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2);
        let arm_world = Mat4::from_translation(Vec3::new(1.0, 8.0, 0.0)) * arm_rot;
        let hand_local = Mat4::from_translation(Vec3::new(4.0, 0.0, 0.0));
        let hand_world = arm_world * hand_local;
        let mut joints = vec![
            JointNode {
                name: String::from("Arm_1_L"),
                parent: None,
                local_matrix: arm_world,
                world_matrix: arm_world,
                inv_bind_matrix: arm_world.inverse(),
            },
            JointNode {
                name: String::from("Hand_L"),
                parent: Some(0),
                local_matrix: hand_local,
                world_matrix: hand_world,
                inv_bind_matrix: hand_world.inverse(),
            },
        ];

        let ibm_before = joints[1].inv_bind_matrix;
        apply_pose_to_joints(&mut joints, CharacterPose::Relaxed);
        assert_eq!(joints[1].inv_bind_matrix, ibm_before);

        let skins = compute_skin_matrices(&joints);
        let v = Vertex {
            position: [5.0, 8.0, 0.0],
            normal: [0.0, 1.0, 0.0],
            uv: [0.0, 0.0],
            color: [1.0; 4],
            joints: [1, 0, 0, 0],
            weights: [1.0, 0.0, 0.0, 0.0],
        };
        let (p, n) = skin_vertex(&v, &skins);
        // Relaxed lowers left arm (-56 deg Z), so hand Y drops well below 8.0.
        assert!(p[1] < 5.5);
        assert!((Vec3::from(n).length() - 1.0).abs() < 1e-4);
    }
}
