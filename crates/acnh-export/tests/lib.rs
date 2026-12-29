//! Round-trip glTF 2.0 specification validation tests using `gltf::Gltf::from_slice`.

use std::collections::BTreeMap;
use std::error::Error;

use acnh_collada::{ComposedCharacter, ComposedMesh, JointNode, MaterialChannel, Vertex, WrapMode};
use acnh_export::{AlphaKind, ExportError, PreparedMaterial, encode_rigged_glb};
use glam::{Mat4, Quat, Vec3};

fn sample_joints() -> Vec<JointNode> {
    let head = Mat4::from_scale_rotation_translation(
        Vec3::new(1.0, 2.0, 1.0),
        Quat::from_rotation_y(0.5),
        Vec3::new(0.0, 9.0, 1.5),
    );
    vec![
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
            local_matrix: head,
            world_matrix: head,
            inv_bind_matrix: head.inverse(),
        },
    ]
}

fn sample_rigged_scene() -> ComposedCharacter {
    let mk_vert = |p: [f32; 3], uv: [f32; 2]| Vertex {
        position: p,
        normal: [0.0, 0.0, 1.0],
        uv,
        color: [0.25, 0.5, 0.75, 1.0],
        joints: [1, 0, 0, 0],
        weights: [1.0, 0.0, 0.0, 0.0],
    };
    let meshes = vec![
        ComposedMesh {
            name: String::from("DegenerateNoVerts"),
            material_key: String::from("body::mSkin"),
            channel: MaterialChannel::default(),
            vertices: vec![],
            indices: vec![0, 1, 2],
        },
        ComposedMesh {
            name: String::from("DegenerateShortIdx"),
            material_key: String::from("body::mSkin"),
            channel: MaterialChannel::default(),
            vertices: vec![mk_vert([0.0, 0.0, 0.0], [0.0, 0.0])],
            indices: vec![0, 0],
        },
        ComposedMesh {
            name: String::from("Body__mSkin"),
            material_key: String::from("body::mSkin"),
            channel: MaterialChannel::default(),
            vertices: vec![
                mk_vert([0.0, 0.0, 0.0], [0.1, 0.2]),
                mk_vert([1.0, 0.0, 0.0], [0.9, 0.2]),
                mk_vert([0.0, 1.0, 0.0], [0.1, 0.8]),
            ],
            indices: vec![0, 1, 2],
        },
    ];
    ComposedCharacter {
        joints: sample_joints(),
        meshes,
    }
}

#[test]
fn encode_rigged_glb_produces_spec_valid_gltf_with_skin_and_textures() -> Result<(), Box<dyn Error>>
{
    let empty = ComposedCharacter {
        joints: vec![],
        meshes: vec![],
    };
    assert_eq!(
        encode_rigged_glb(&empty, &BTreeMap::new()).err(),
        Some(ExportError::EmptyScene)
    );

    let scene = sample_rigged_scene();
    let mut mats = BTreeMap::new();
    mats.insert(
        String::from("body::mSkin"),
        PreparedMaterial {
            albedo_png: vec![137, 80, 78, 71, 13, 10, 26, 10],
            normal_png: Some(vec![137, 80, 78, 71, 13, 10, 26, 10]),
            orm_png: Some(vec![137, 80, 78, 71, 13, 10, 26, 10]),
            alpha: AlphaKind::Opaque,
            wrap_s: WrapMode::Repeat,
            wrap_t: WrapMode::ClampToEdge,
        },
    );

    let summary = encode_rigged_glb(&scene, &mats)?;
    assert_eq!(summary.triangle_count, 1);
    assert_eq!(summary.vertex_count, 3);
    assert_eq!(summary.joint_count, 2);
    assert_glb_chunk_alignment(&summary.glb_bytes)?;

    let mut odd_scene = sample_rigged_scene();
    odd_scene.meshes[2].name.push('X');
    let odd_sum = encode_rigged_glb(&odd_scene, &mats)?;
    assert_glb_chunk_alignment(&odd_sum.glb_bytes)?;

    let parsed = gltf::Gltf::from_slice(&summary.glb_bytes)?;
    verify_gltf_nodes(&parsed);
    verify_gltf_accessors(&parsed);
    Ok(())
}

fn assert_glb_chunk_alignment(glb_bytes: &[u8]) -> Result<(), Box<dyn Error>> {
    let header_len = u32::from_le_bytes([glb_bytes[8], glb_bytes[9], glb_bytes[10], glb_bytes[11]]);
    let json_len = u32::from_le_bytes([glb_bytes[12], glb_bytes[13], glb_bytes[14], glb_bytes[15]]);
    assert_eq!(usize::try_from(header_len)?, glb_bytes.len());
    assert_eq!(json_len % 4, 0);
    assert_eq!(glb_bytes.len() % 4, 0);
    let parsed = gltf::Gltf::from_slice(glb_bytes)?;
    assert_eq!(parsed.scenes().count(), 1);
    Ok(())
}

fn verify_gltf_nodes(parsed: &gltf::Gltf) {
    assert_eq!(parsed.skins().count(), 1);
    assert_eq!(parsed.meshes().count(), 1);
    assert_eq!(parsed.materials().count(), 1);
    assert_eq!(parsed.images().count(), 3);

    let nodes: Vec<_> = parsed.nodes().collect();
    assert_eq!(nodes.len(), 3);
    assert_eq!(nodes[0].name(), Some("Root"));
    assert_eq!(nodes[1].name(), Some("Head"));
    let trs = nodes[1].transform().decomposed();
    assert!((trs.0[1] - 9.0).abs() < 1e-4);
    assert!(trs.1[1].abs() > 0.1);
    assert!((trs.2[1] - 2.0).abs() < 1e-4);
    assert_eq!(nodes[2].name(), Some("Body__mSkin"));
    assert!(nodes[2].mesh().is_some());
    assert!(nodes[2].skin().is_some());
}

fn verify_gltf_accessors(parsed: &gltf::Gltf) {
    for mesh in parsed.meshes() {
        for prim in mesh.primitives() {
            assert_eq!(
                prim.get(&gltf::Semantic::Positions).map(|a| a.index()),
                Some(1)
            );
            assert_eq!(
                prim.get(&gltf::Semantic::Normals).map(|a| a.index()),
                Some(2)
            );
            assert_eq!(
                prim.get(&gltf::Semantic::TexCoords(0)).map(|a| a.index()),
                Some(3)
            );
            assert!(prim.get(&gltf::Semantic::Colors(0)).is_none());
            assert_eq!(
                prim.get(&gltf::Semantic::Joints(0)).map(|a| a.index()),
                Some(4)
            );
            assert_eq!(
                prim.get(&gltf::Semantic::Weights(0)).map(|a| a.index()),
                Some(5)
            );
            assert_eq!(prim.indices().map(|a| a.index()), Some(6));
        }
    }
    assert_eq!(
        parsed
            .skins()
            .next()
            .and_then(|s| s.inverse_bind_matrices())
            .map(|a| a.index()),
        Some(0)
    );
}
