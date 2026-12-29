//! COLLADA `<library_visual_scenes>` skeleton joint hierarchy parser.

use glam::Mat4;
use roxmltree::Node;

use crate::math_parse::{mat4_from_row_major, parse_f32_list};
use crate::types::{ColladaError, JointNode};

/// Extracts the topological skeleton `JOINT` hierarchy from `<library_visual_scenes>`.
///
/// # Errors
///
/// Returns [`ColladaError`] if any `<matrix>` contains malformed floats.
pub fn parse_joint_tree(root: Node<'_, '_>) -> Result<Vec<JointNode>, ColladaError> {
    let mut joints = Vec::new();
    for lib in root
        .children()
        .filter(|n| n.has_tag_name("library_visual_scenes"))
    {
        for scene in lib.children().filter(|n| n.has_tag_name("visual_scene")) {
            for node in scene.children().filter(|n| n.has_tag_name("node")) {
                collect_joints_recursive(node, None, Mat4::IDENTITY, &mut joints)?;
            }
        }
    }
    Ok(joints)
}

fn collect_joints_recursive(
    node: Node<'_, '_>,
    parent_joint: Option<usize>,
    parent_world: Mat4,
    joints: &mut Vec<JointNode>,
) -> Result<(), ColladaError> {
    let local_matrix = parse_node_matrix(node)?;
    let world_matrix = parent_world * local_matrix;
    let is_joint = node.attribute("type") == Some("JOINT");

    let next_parent = if is_joint {
        let name = node
            .attribute("sid")
            .or_else(|| node.attribute("name"))
            .or_else(|| node.attribute("id"))
            .unwrap_or("Root")
            .to_owned();
        let idx = joints.len();
        joints.push(JointNode {
            name,
            parent: parent_joint,
            local_matrix,
            world_matrix,
            inv_bind_matrix: world_matrix.inverse(),
        });
        Some(idx)
    } else {
        parent_joint
    };

    for child in node.children().filter(|n| n.has_tag_name("node")) {
        collect_joints_recursive(child, next_parent, world_matrix, joints)?;
    }
    Ok(())
}

fn parse_node_matrix(node: Node<'_, '_>) -> Result<Mat4, ColladaError> {
    let Some(mat_el) = node.children().find(|n| n.has_tag_name("matrix")) else {
        return Ok(Mat4::IDENTITY);
    };
    let floats = parse_f32_list(mat_el.text().unwrap_or(""))?;
    mat4_from_row_major(&floats)
}

#[cfg(test)]
mod tests {
    use super::*;
    use roxmltree::Document;

    #[test]
    fn parse_joint_tree_accumulates_parent_world_transforms() -> Result<(), ColladaError> {
        let xml = r#"<COLLADA><library_visual_scenes><visual_scene>
          <node type="JOINT" sid="Root">
            <matrix>1 0 0 0 0 1 0 2 0 0 1 0 0 0 0 1</matrix>
            <node type="JOINT" sid="Child">
              <matrix>1 0 0 0 0 1 0 3 0 0 1 0 0 0 0 1</matrix>
            </node>
          </node>
        </visual_scene></library_visual_scenes></COLLADA>"#;
        let doc = Document::parse(xml).map_err(|e| ColladaError::XmlParse(e.to_string()))?;
        let joints = parse_joint_tree(doc.root_element())?;
        assert_eq!(joints.len(), 2);
        assert_eq!(joints[1].parent, Some(0));
        assert!((joints[1].world_matrix.w_axis.y - 5.0).abs() < 1e-5);
        assert!((joints[1].world_matrix.w_axis.w - 1.0).abs() < 1e-5);
        Ok(())
    }
}
