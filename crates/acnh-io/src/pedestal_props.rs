//! Loaders for real 3D ACNH cliff block (`Cliff0A_0.dae`) and spring weed (`Plt/Weed/Spr`) props.

use std::collections::BTreeMap;
use std::path::Path;

use acnh_collada::Vertex;
use acnh_export::AlphaKind;
use glam::{Mat4, Quat, Vec3};
use image::{Rgba, RgbaImage};

use crate::grass_pedestal::PedestalTextures;
use crate::material_pack::open_rgba_opt;
use crate::path_naming::read_and_parse_dae;
use crate::pixel_ops::apply_opacity_mask;
use crate::types::RgbaSurface;

const WEED_SPR_REL: &str = "Plt/Weed/Spr/PltWeedSpr.Nin_NX_NVN";
const FLD_UNIT_REL: &str = "Fld/Unit/FldUnit.Nin_NX_NVN";
const CLIFF_UNIT_REL: &str = "Fld/Unit/Cliff/FldUnitCliff.Nin_NX_NVN";
const CLIFF_DAE_FILE: &str = "Cliff0A_0.dae";
const CLIFF_TOP_Y: f32 = -0.39;
const CLIFF_HEIGHT_SCALE: f32 = 0.14;

/// A single textured 3D prop sub-mesh ready to render alongside the pedestal.
pub struct PedestalPropMesh {
    /// Debug label for GPU buffers.
    pub label: String,
    /// Transformed world-space vertices.
    pub vertices: Vec<Vertex>,
    /// Triangle index buffer (`u32`).
    pub indices: Vec<u32>,
    /// Albedo RGBA8 surface (with alpha cutout baked when `_OP.png` is present).
    pub albedo: RgbaSurface,
    /// Alpha rendering mode (`Opaque` for cliff/top grass, `Mask` for foliage cutouts).
    pub alpha: AlphaKind,
}

#[derive(Clone, Copy)]
struct WeedPlacement {
    dae_file: &'static str,
    pos: [f32; 3],
    yaw_rad: f32,
    scale: f32,
}

const WEED_PLACEMENTS: &[WeedPlacement] = &[
    WeedPlacement {
        dae_file: "PltWeedSpr1B.dae",
        pos: [-2.85, -0.02, -1.75],
        yaw_rad: 0.45,
        scale: 0.58,
    },
    WeedPlacement {
        dae_file: "PltWeedSpr1C.dae",
        pos: [2.55, -0.02, -1.45],
        yaw_rad: -0.95,
        scale: 0.50,
    },
];

/// Loads the squarish 3D ACNH cliff block (`Cliff0A_0.dae`) with real game textures.
///
/// Compresses the 15-unit game cliff wall vertically below `Y = -0.39` so it forms a chunky,
/// diorama-proportioned floating island block with the top grass flush at `Y = 0.0`.
#[must_use]
pub fn load_pedestal_cliff_props(
    dump_root: &Path,
    textures: &PedestalTextures,
) -> Vec<PedestalPropMesh> {
    let dae_path = dump_root.join(CLIFF_UNIT_REL).join(CLIFF_DAE_FILE);
    let Ok(parsed) = read_and_parse_dae(&dae_path) else {
        return Vec::new();
    };
    let fringe = load_cliff_grass_fringe(dump_root, textures.grass_rgb);
    let mut out = Vec::new();
    for sub in parsed.meshes {
        if sub.name.starts_with("PGrass") || sub.name.starts_with("GrassB") {
            continue;
        }
        let Some((albedo, alpha)) =
            select_cliff_material(&sub.material_name, textures, fringe.as_ref())
        else {
            continue;
        };
        let vertices = sub
            .vertices
            .into_iter()
            .map(squash_cliff_vertex_height)
            .collect();
        out.push(PedestalPropMesh {
            label: format!("cliff_{}", sub.name),
            vertices,
            indices: sub.indices,
            albedo,
            alpha,
        });
    }
    out
}

/// Loads real 3D spring weeds from `ACNH2.0/Plt/Weed/Spr/PltWeedSpr.Nin_NX_NVN`.
///
/// Returns an empty list if the dump directory does not include field plant models.
#[must_use]
pub fn load_pedestal_weed_props(dump_root: &Path) -> Vec<PedestalPropMesh> {
    let weed_dir = dump_root.join(WEED_SPR_REL);
    if !weed_dir.is_dir() {
        return Vec::new();
    }
    let mut mat_cache: BTreeMap<String, RgbaSurface> = BTreeMap::new();
    let mut out = Vec::new();
    for placement in WEED_PLACEMENTS {
        append_weed_placement(&weed_dir, *placement, &mut mat_cache, &mut out);
    }
    out
}

/// Builds the serrated ACNH grass-overhang alpha texture (`mGrassCliffXlu_OP.png`) tinted green.
#[must_use]
pub fn load_cliff_grass_fringe(dump_root: &Path, grass_rgb: [u8; 3]) -> Option<RgbaSurface> {
    let op_path = dump_root.join(FLD_UNIT_REL).join("mGrassCliffXlu_OP.png");
    let op_img = open_rgba_opt(&op_path)?;
    let mut out = RgbaImage::new(op_img.width(), op_img.height());
    for (dst, px) in out.pixels_mut().zip(op_img.pixels()) {
        *dst = Rgba([grass_rgb[0], grass_rgb[1], grass_rgb[2], px[0]]);
    }
    Some(RgbaSurface {
        width: out.width(),
        height: out.height(),
        rgba: out.into_raw(),
    })
}

fn select_cliff_material(
    mat_name: &str,
    textures: &PedestalTextures,
    fringe: Option<&RgbaSurface>,
) -> Option<(RgbaSurface, AlphaKind)> {
    match mat_name {
        "mGrass" => Some((textures.grass_albedo.clone(), AlphaKind::Opaque)),
        "mCliff" => Some((textures.cliff_albedo.clone(), AlphaKind::Opaque)),
        "mGrassCliffXlu" => fringe.cloned().map(|f| (f, AlphaKind::Mask)),
        _ => None,
    }
}

fn squash_cliff_vertex_height(v: Vertex) -> Vertex {
    let y = v.position[1];
    let squashed_y = if y < CLIFF_TOP_Y {
        CLIFF_TOP_Y + (y - CLIFF_TOP_Y) * CLIFF_HEIGHT_SCALE
    } else {
        y
    };
    Vertex {
        position: [v.position[0], squashed_y, v.position[2]],
        ..v
    }
}

fn append_weed_placement(
    weed_dir: &Path,
    placement: WeedPlacement,
    mat_cache: &mut BTreeMap<String, RgbaSurface>,
    out: &mut Vec<PedestalPropMesh>,
) {
    let dae_path = weed_dir.join(placement.dae_file);
    let Ok(parsed) = read_and_parse_dae(&dae_path) else {
        return;
    };
    let xform = Mat4::from_scale_rotation_translation(
        Vec3::splat(placement.scale),
        Quat::from_rotation_y(placement.yaw_rad),
        Vec3::from(placement.pos),
    );
    for sub in parsed.meshes {
        if sub.vertices.is_empty() || sub.indices.len() < 3 {
            continue;
        }
        let albedo = mat_cache
            .entry(sub.material_name.clone())
            .or_insert_with(|| load_weed_albedo(weed_dir, &sub.material_name))
            .clone();
        let vertices = sub
            .vertices
            .into_iter()
            .map(|v| Vertex {
                position: xform.transform_point3(Vec3::from(v.position)).to_array(),
                normal: xform
                    .transform_vector3(Vec3::from(v.normal))
                    .normalize_or_zero()
                    .to_array(),
                ..v
            })
            .collect();
        out.push(PedestalPropMesh {
            label: format!("{}_{}", placement.dae_file, sub.name),
            vertices,
            indices: sub.indices,
            albedo,
            alpha: AlphaKind::Mask,
        });
    }
}

fn load_weed_albedo(weed_dir: &Path, mat_name: &str) -> RgbaSurface {
    let alb_path = weed_dir.join(format!("{mat_name}_Alb.png"));
    let mut img = open_rgba_opt(&alb_path)
        .unwrap_or_else(|| RgbaImage::from_pixel(4, 4, Rgba([96, 168, 68, 255])));
    let op_path = weed_dir.join(format!("{mat_name}_OP.png"));
    if let Some(op) = open_rgba_opt(&op_path) {
        apply_opacity_mask(&mut img, &op);
    }
    RgbaSurface {
        width: img.width(),
        height: img.height(),
        rgba: img.into_raw(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_dump_returns_empty_props_and_squash_preserves_top_surface() {
        assert_eq!(
            load_pedestal_weed_props(Path::new("/nonexistent/acnh")).len(),
            0
        );
        assert!(load_cliff_grass_fringe(Path::new("/nonexistent/acnh"), [90, 160, 60]).is_none());

        let top_v = Vertex {
            position: [1.0, 0.0, -2.0],
            normal: [0.0, 1.0, 0.0],
            uv: [0.0; 2],
            color: [1.0; 4],
            joints: [0; 4],
            weights: [0.0; 4],
        };
        assert!((squash_cliff_vertex_height(top_v).position[1] - 0.0).abs() < 1e-5);
        let deep_v = Vertex {
            position: [1.0, -15.0, -2.0],
            ..top_v
        };
        assert!(squash_cliff_vertex_height(deep_v).position[1] > -3.0);
    }
}
