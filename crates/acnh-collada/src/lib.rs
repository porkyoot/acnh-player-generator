//! Pure I/O-free COLLADA 1.4.1 `.dae` parser and rigged scene composer.

mod body_filter;
/// Unified character skeleton and wearable mesh composer.
pub mod composer;
mod geometry_xml;
mod joint_merger;
mod materials_xml;
mod math_parse;
/// Forward-kinematics skeletal pose evaluator and CPU linear-blend skinning.
pub mod pose_eval;
mod skeleton_xml;
mod skin_xml;
/// Core parsed COLLADA and composed scene data structures.
pub mod types;
mod vertex_reader;

use roxmltree::Document;

pub use composer::{BodyFilter, ComposedCharacter, ComposedMesh, WearablePart, compose_character};
pub use pose_eval::{apply_pose_to_joints, compute_skin_matrices, skin_vertex};
pub use types::{
    ColladaError, JointNode, MaterialChannel, ParsedDae, ParsedSubMesh, Vertex, WrapMode,
};

/// Parses a COLLADA 1.4.1 `.dae` XML document string into a [`ParsedDae`].
///
/// # Errors
///
/// Returns [`ColladaError`] if the XML is malformed or required numeric arrays are invalid.
pub fn parse_dae(xml_source: &str) -> Result<ParsedDae, ColladaError> {
    let clean = xml_source.strip_prefix('\u{feff}').unwrap_or(xml_source);
    let doc = Document::parse(clean).map_err(|e| ColladaError::XmlParse(e.to_string()))?;
    let root = doc.root_element();

    let materials = materials_xml::parse_materials(root);
    let mut joints = skeleton_xml::parse_joint_tree(root)?;
    let skin_map = skin_xml::parse_controllers(root, &mut joints)?;
    let meshes = geometry_xml::parse_geometries(root, &skin_map)?;

    Ok(ParsedDae {
        joints,
        materials,
        meshes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINIMAL_DAE: &str = "\u{feff}<?xml version=\"1.0\" encoding=\"utf-8\"?>
<COLLADA xmlns=\"http://www.collada.org/2005/11/COLLADASchema\" version=\"1.4.1\">
  <library_images>
    <image id=\"mTest_Alb\"><init_from>mTest_Alb.png</init_from></image>
  </library_images>
  <library_materials>
    <material id=\"mTest\"><instance_effect url=\"#Eff\"/></material>
  </library_materials>
  <library_effects>
    <effect id=\"Eff\"><profile_COMMON>
      <newparam sid=\"surf\"><surface type=\"2D\"><init_from>mTest_Alb</init_from></surface></newparam>
      <newparam sid=\"samp\"><sampler2D><source>surf</source><wrap_s>CLAMP</wrap_s><wrap_t>MIRROR</wrap_t></sampler2D></newparam>
      <technique sid=\"common\"><phong><diffuse><texture texture=\"samp\" texcoord=\"CHANNEL0\"/></diffuse></phong></technique>
    </profile_COMMON></effect>
  </library_effects>
  <library_geometries>
    <geometry id=\"Geo\" name=\"MeshA\">
      <mesh>
        <source id=\"pos\"><float_array count=\"9\">0 0 0 1 0 0 0 1 0</float_array></source>
        <source id=\"nrm\"><float_array count=\"9\">0 0 1 0 0 1 0 0 1</float_array></source>
        <source id=\"uv\"><float_array count=\"6\">0 0 1 0 0 1</float_array></source>
        <vertices id=\"vtx\"><input semantic=\"POSITION\" source=\"#pos\"/></vertices>
        <triangles material=\"mTest\" count=\"1\">
          <input semantic=\"VERTEX\" source=\"#vtx\" offset=\"0\"/>
          <input semantic=\"NORMAL\" source=\"#nrm\" offset=\"1\"/>
          <input semantic=\"TEXCOORD\" source=\"#uv\" offset=\"2\" set=\"0\"/>
          <p>0 0 0 1 1 1 2 2 2</p>
        </triangles>
      </mesh>
    </geometry>
  </library_geometries>
  <library_visual_scenes>
    <visual_scene id=\"Scene\">
      <node id=\"Arm\" name=\"Armature\" type=\"NODE\">
        <node id=\"J0\" name=\"Root\" type=\"JOINT\">
          <matrix>1 0 0 0 0 1 0 2 0 0 1 0 0 0 0 1</matrix>
        </node>
      </node>
    </visual_scene>
  </library_visual_scenes>
</COLLADA>";

    #[test]
    fn parse_dae_handles_bom_materials_joints_and_uv_flip() -> Result<(), ColladaError> {
        let parsed = parse_dae(MINIMAL_DAE)?;
        assert_eq!(parsed.joints.len(), 1);
        assert_eq!(parsed.joints[0].name, "Root");
        assert!((parsed.joints[0].world_matrix.w_axis.y - 2.0).abs() < 1e-5);

        let mat = parsed.materials.get("mTest");
        assert!(mat.is_some());
        if let Some(m) = mat {
            assert_eq!(m.diffuse_image.as_deref(), Some("mTest_Alb.png"));
            assert_eq!(m.wrap_s, WrapMode::ClampToEdge);
            assert_eq!(m.wrap_t, WrapMode::MirroredRepeat);
        }

        assert_eq!(parsed.meshes.len(), 1);
        assert_eq!(parsed.meshes[0].vertices.len(), 3);
        // COLLADA t=0 flips to glTF v=1.0, t=1 flips to v=0.0
        assert!((parsed.meshes[0].vertices[0].uv[1] - 1.0).abs() < 1e-5);
        assert!((parsed.meshes[0].vertices[2].uv[1] - 0.0).abs() < 1e-5);
        Ok(())
    }
}
