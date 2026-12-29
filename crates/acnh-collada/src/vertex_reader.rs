//! Float-array vertex attribute reader and UV top-left coordinate normalizer.

use crate::types::Vertex;

pub(crate) struct FloatSource {
    pub data: Vec<f32>,
    pub stride: Option<usize>,
}

#[derive(Default)]
pub(crate) struct InputLayout<'a> {
    pub stride: usize,
    pub pos: Option<(usize, &'a FloatSource)>,
    pub nrm: Option<(usize, &'a FloatSource)>,
    pub uv0: Option<(usize, &'a FloatSource)>,
    pub col: Option<(usize, &'a FloatSource)>,
}

pub(crate) fn assemble_vertex(
    key: [usize; 4],
    pos_src: &FloatSource,
    layout: &InputLayout<'_>,
    skin_weights: Option<&[([u16; 4], [f32; 4])]>,
) -> Vertex {
    let position = read_vec3(pos_src, key[0], [0.0, 0.0, 0.0]);
    let normal = layout.nrm.map_or([0.0, 1.0, 0.0], |(_, src)| {
        read_vec3(src, key[1], [0.0, 1.0, 0.0])
    });
    let raw_uv = layout
        .uv0
        .map_or([0.0, 0.0], |(_, src)| read_vec2(src, key[2]));
    let uv = [raw_uv[0], 1.0 - raw_uv[1]];
    let color = layout
        .col
        .map_or([1.0, 1.0, 1.0, 1.0], |(_, src)| read_color(src, key[3]));
    let (joints, weights) = skin_weights
        .and_then(|sw| sw.get(key[0]).copied())
        .unwrap_or(([0, 0, 0, 0], [1.0, 0.0, 0.0, 0.0]));

    Vertex {
        position,
        normal,
        uv,
        color,
        joints,
        weights,
    }
}

fn read_vec2(src: &FloatSource, idx: usize) -> [f32; 2] {
    let base = idx * src.stride.unwrap_or(2).max(2);
    [
        src.data.get(base).copied().unwrap_or(0.0),
        src.data.get(base + 1).copied().unwrap_or(0.0),
    ]
}

fn read_vec3(src: &FloatSource, idx: usize, fallback: [f32; 3]) -> [f32; 3] {
    let base = idx * src.stride.unwrap_or(3).max(3);
    let Some(slice) = src.data.get(base..base + 3) else {
        return fallback;
    };
    [slice[0], slice[1], slice[2]]
}

fn read_color(src: &FloatSource, idx: usize) -> [f32; 4] {
    let stride = src.stride.unwrap_or(4).max(3);
    let base = idx * stride;
    let r = src.data.get(base).copied().unwrap_or(1.0);
    let g = src.data.get(base + 1).copied().unwrap_or(1.0);
    let b = src.data.get(base + 2).copied().unwrap_or(1.0);
    let a = if stride >= 4 {
        src.data.get(base + 3).copied().unwrap_or(1.0)
    } else {
        1.0
    };
    [r, g, b, a]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assemble_vertex_flips_uv_and_handles_rgba_colors() {
        let pos = FloatSource {
            data: vec![0.0, 0.0, 0.0, 1.0, 2.0, 3.0],
            stride: Some(3),
        };
        let nrm = FloatSource {
            data: vec![1.0, 0.0, 0.0, 0.0, 0.0, 1.0],
            stride: Some(3),
        };
        let uv = FloatSource {
            data: vec![0.0, 0.0, 0.25, 0.2],
            stride: None,
        };
        let col = FloatSource {
            data: vec![0.0, 0.0, 0.0, 0.0, 0.5, 0.6, 0.7, 0.8],
            stride: Some(4),
        };
        let layout = InputLayout {
            stride: 4,
            pos: Some((0, &pos)),
            nrm: Some((1, &nrm)),
            uv0: Some((2, &uv)),
            col: Some((3, &col)),
        };
        let v = assemble_vertex([1, 1, 1, 1], &pos, &layout, None);
        assert_eq!(v.position, [1.0, 2.0, 3.0]);
        assert_eq!(v.normal, [0.0, 0.0, 1.0]);
        assert!((v.uv[0] - 0.25).abs() < 1e-6);
        assert!((v.uv[1] - 0.8).abs() < 1e-6);
        assert_eq!(v.color, [0.5, 0.6, 0.7, 0.8]);
    }
}
