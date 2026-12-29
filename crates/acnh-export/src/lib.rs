//! Pure I/O-free rigged glTF 2.0 binary (`.glb`) encoder.

mod bin_packer;
mod materials_builder;
mod schema;
mod skeleton_builder;
/// Material input descriptors, export summary metrics, and encoding errors.
pub mod types;

use std::collections::BTreeMap;

use acnh_collada::{ComposedCharacter, ComposedMesh};

use crate::bin_packer::BinPacker;
use crate::materials_builder::MaterialRegistry;
use crate::schema::{Asset, Attributes, Buffer, GltfRoot, Mesh, Node, Primitive, Scene};
use crate::skeleton_builder::{SkeletonGraph, build_skeleton_nodes};
pub use crate::types::{AlphaKind, ExportError, ExportSummary, PreparedMaterial};

const GLB_MAGIC: u32 = 0x4654_6C67;
const GLB_VERSION: u32 = 2;
const CHUNK_JSON: u32 = 0x4E4F_534A;
const CHUNK_BIN: u32 = 0x004E_4942;
const TRIANGLES_MODE: u32 = 4;

struct EncodedMeshes {
    gltf_meshes: Vec<Mesh>,
    vertex_count: usize,
    triangle_count: usize,
}

struct MeshBuildEnv<'a> {
    skel: &'a mut SkeletonGraph,
    mat_reg: &'a mut MaterialRegistry,
    packer: &'a mut BinPacker,
}

/// Encodes a rigged [`ComposedCharacter`] and its PNG materials into a self-contained `.glb`.
///
/// # Errors
///
/// Returns [`ExportError`] if the scene contains zero triangles or exceeds 32-bit GLB bounds.
pub fn encode_rigged_glb(
    character: &ComposedCharacter,
    materials: &BTreeMap<String, PreparedMaterial>,
) -> Result<ExportSummary, ExportError> {
    let non_empty: Vec<&ComposedMesh> = character
        .meshes
        .iter()
        .filter(|m| !m.vertices.is_empty() && m.indices.len() >= 3)
        .collect();
    if non_empty.is_empty() {
        return Err(ExportError::EmptyScene);
    }

    let mut packer = BinPacker::default();
    let mut mat_reg = MaterialRegistry::default();
    let mut skel = build_skeleton_nodes(&character.joints, &mut packer);
    let encoded = build_gltf_meshes(
        &non_empty,
        materials,
        &mut MeshBuildEnv {
            skel: &mut skel,
            mat_reg: &mut mat_reg,
            packer: &mut packer,
        },
    );

    let root = build_gltf_root(skel, encoded.gltf_meshes, mat_reg, &mut packer);
    let glb_bytes = assemble_glb_container(&root, &packer.bytes)?;
    Ok(ExportSummary {
        glb_bytes,
        triangle_count: encoded.triangle_count,
        vertex_count: encoded.vertex_count,
        joint_count: character.joints.len(),
    })
}

fn build_gltf_root(
    skel: SkeletonGraph,
    meshes: Vec<Mesh>,
    mat_reg: MaterialRegistry,
    packer: &mut BinPacker,
) -> GltfRoot {
    GltfRoot {
        asset: Asset {
            version: "2.0",
            generator: "acnh-wardrobe 0.1.0",
        },
        scene: 0,
        scenes: vec![Scene {
            name: "Character",
            nodes: skel.root_nodes,
        }],
        nodes: skel.nodes,
        skins: skel.skin.into_iter().collect(),
        meshes,
        materials: mat_reg.materials,
        textures: mat_reg.textures,
        images: mat_reg.images,
        samplers: mat_reg.samplers,
        accessors: std::mem::take(&mut packer.accessors),
        buffer_views: std::mem::take(&mut packer.views),
        buffers: vec![Buffer {
            byte_length: packer.bytes.len(),
        }],
    }
}

fn build_gltf_meshes(
    non_empty: &[&ComposedMesh],
    materials: &BTreeMap<String, PreparedMaterial>,
    env: &mut MeshBuildEnv<'_>,
) -> EncodedMeshes {
    let has_skin = env.skel.skin.is_some();
    let mut gltf_meshes = Vec::with_capacity(non_empty.len());
    let mut vertex_count = 0_usize;
    let mut triangle_count = 0_usize;

    for &mesh in non_empty {
        vertex_count += mesh.vertices.len();
        triangle_count += mesh.indices.len() / 3;
        let mat_idx = env.mat_reg.intern(
            &mesh.material_key,
            materials.get(&mesh.material_key),
            env.packer,
        );
        let prim = encode_primitive(mesh, mat_idx, has_skin, env.packer);
        let mesh_idx = gltf_meshes.len();
        gltf_meshes.push(Mesh {
            name: mesh.name.clone(),
            primitives: vec![prim],
        });

        let node_idx = env.skel.nodes.len();
        env.skel.nodes.push(Node {
            name: mesh.name.clone(),
            mesh: Some(mesh_idx),
            skin: if has_skin { Some(0) } else { None },
            ..Node::default()
        });
        env.skel.root_nodes.push(node_idx);
    }

    EncodedMeshes {
        gltf_meshes,
        vertex_count,
        triangle_count,
    }
}

fn encode_primitive(
    mesh: &ComposedMesh,
    material: usize,
    has_skin: bool,
    packer: &mut BinPacker,
) -> Primitive {
    let positions: Vec<[f32; 3]> = mesh.vertices.iter().map(|v| v.position).collect();
    let normals: Vec<[f32; 3]> = mesh.vertices.iter().map(|v| v.normal).collect();
    let uvs: Vec<[f32; 2]> = mesh.vertices.iter().map(|v| v.uv).collect();

    let position = packer.push_positions(&positions);
    let normal = packer.push_vec3(&normals);
    let texcoord_0 = packer.push_vec2(&uvs);

    let (joints_0, weights_0) = if has_skin {
        let j: Vec<[u16; 4]> = mesh.vertices.iter().map(|v| v.joints).collect();
        let w: Vec<[f32; 4]> = mesh.vertices.iter().map(|v| v.weights).collect();
        (
            Some(packer.push_joints_u16(&j)),
            Some(packer.push_vec4_f32(&w)),
        )
    } else {
        (None, None)
    };
    let indices = packer.push_indices_u32(&mesh.indices);

    Primitive {
        attributes: Attributes {
            position,
            normal,
            texcoord_0,
            joints_0,
            weights_0,
        },
        indices,
        material,
        mode: TRIANGLES_MODE,
    }
}

fn assemble_glb_container(root: &GltfRoot, bin_bytes: &[u8]) -> Result<Vec<u8>, ExportError> {
    let mut json_bytes =
        serde_json::to_vec(root).map_err(|e| ExportError::JsonSerialize(e.to_string()))?;
    while !json_bytes.len().is_multiple_of(4) {
        json_bytes.push(b' ');
    }
    let total_usize = 12 + 8 + json_bytes.len() + 8 + bin_bytes.len();
    let total_u32 = u32::try_from(total_usize).map_err(|_| ExportError::SizeOverflow)?;
    let json_len = u32::try_from(json_bytes.len()).map_err(|_| ExportError::SizeOverflow)?;
    let bin_len = u32::try_from(bin_bytes.len()).map_err(|_| ExportError::SizeOverflow)?;

    let mut out = Vec::with_capacity(total_usize);
    out.extend_from_slice(&GLB_MAGIC.to_le_bytes());
    out.extend_from_slice(&GLB_VERSION.to_le_bytes());
    out.extend_from_slice(&total_u32.to_le_bytes());
    out.extend_from_slice(&json_len.to_le_bytes());
    out.extend_from_slice(&CHUNK_JSON.to_le_bytes());
    out.extend_from_slice(&json_bytes);
    out.extend_from_slice(&bin_len.to_le_bytes());
    out.extend_from_slice(&CHUNK_BIN.to_le_bytes());
    out.extend_from_slice(bin_bytes);
    Ok(out)
}
