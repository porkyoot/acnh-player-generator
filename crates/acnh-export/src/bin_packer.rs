//! 4-byte aligned glTF 2.0 binary chunk (`BIN`) builder and accessor emitter.

use bytemuck::cast_slice;
use glam::Mat4;

use crate::schema::{Accessor, BufferView};

const ARRAY_BUFFER: u32 = 34962;
const ELEMENT_ARRAY_BUFFER: u32 = 34963;
const COMP_U16: u32 = 5123;
const COMP_U32: u32 = 5125;
const COMP_F32: u32 = 5126;

#[derive(Default)]
pub(crate) struct BinPacker {
    pub bytes: Vec<u8>,
    pub views: Vec<BufferView>,
    pub accessors: Vec<Accessor>,
}

#[derive(Clone, Copy)]
struct AccessorSpec {
    target: Option<u32>,
    component_type: u32,
    count: usize,
    kind: &'static str,
}

impl BinPacker {
    /// Appends raw image PNG bytes and returns the created `bufferView` index.
    pub fn push_image_view(&mut self, png_bytes: &[u8]) -> usize {
        self.push_raw_view(png_bytes, None)
    }

    /// Appends `POSITION` `[f32; 3]` slice with mandatory glTF `min`/`max` bounds.
    pub fn push_positions(&mut self, positions: &[[f32; 3]]) -> usize {
        let mut min = [f32::INFINITY; 3];
        let mut max = [f32::NEG_INFINITY; 3];
        for p in positions {
            for i in 0..3 {
                min[i] = min[i].min(p[i]);
                max[i] = max[i].max(p[i]);
            }
        }
        let view = self.push_raw_view(cast_slice(positions), Some(ARRAY_BUFFER));
        let idx = self.accessors.len();
        self.accessors.push(Accessor {
            buffer_view: view,
            component_type: COMP_F32,
            count: positions.len(),
            kind: "VEC3",
            min: Some(min.to_vec()),
            max: Some(max.to_vec()),
        });
        idx
    }

    pub fn push_vec3(&mut self, values: &[[f32; 3]]) -> usize {
        self.push_typed(
            cast_slice(values),
            AccessorSpec {
                target: Some(ARRAY_BUFFER),
                component_type: COMP_F32,
                count: values.len(),
                kind: "VEC3",
            },
        )
    }

    pub fn push_vec2(&mut self, values: &[[f32; 2]]) -> usize {
        self.push_typed(
            cast_slice(values),
            AccessorSpec {
                target: Some(ARRAY_BUFFER),
                component_type: COMP_F32,
                count: values.len(),
                kind: "VEC2",
            },
        )
    }

    pub fn push_vec4_f32(&mut self, values: &[[f32; 4]]) -> usize {
        self.push_typed(
            cast_slice(values),
            AccessorSpec {
                target: Some(ARRAY_BUFFER),
                component_type: COMP_F32,
                count: values.len(),
                kind: "VEC4",
            },
        )
    }

    pub fn push_joints_u16(&mut self, values: &[[u16; 4]]) -> usize {
        self.push_typed(
            cast_slice(values),
            AccessorSpec {
                target: Some(ARRAY_BUFFER),
                component_type: COMP_U16,
                count: values.len(),
                kind: "VEC4",
            },
        )
    }

    pub fn push_indices_u32(&mut self, indices: &[u32]) -> usize {
        self.push_typed(
            cast_slice(indices),
            AccessorSpec {
                target: Some(ELEMENT_ARRAY_BUFFER),
                component_type: COMP_U32,
                count: indices.len(),
                kind: "SCALAR",
            },
        )
    }

    pub fn push_mat4_ibms(&mut self, matrices: &[Mat4]) -> usize {
        let cols: Vec<[f32; 16]> = matrices.iter().map(Mat4::to_cols_array).collect();
        self.push_typed(
            cast_slice(&cols),
            AccessorSpec {
                target: None,
                component_type: COMP_F32,
                count: cols.len(),
                kind: "MAT4",
            },
        )
    }

    fn push_typed(&mut self, raw: &[u8], spec: AccessorSpec) -> usize {
        let view = self.push_raw_view(raw, spec.target);
        let idx = self.accessors.len();
        self.accessors.push(Accessor {
            buffer_view: view,
            component_type: spec.component_type,
            count: spec.count,
            kind: spec.kind,
            min: None,
            max: None,
        });
        idx
    }

    fn push_raw_view(&mut self, raw: &[u8], target: Option<u32>) -> usize {
        while !self.bytes.len().is_multiple_of(4) {
            self.bytes.push(0);
        }
        let byte_offset = self.bytes.len();
        self.bytes.extend_from_slice(raw);
        let byte_length = raw.len();
        while !self.bytes.len().is_multiple_of(4) {
            self.bytes.push(0);
        }
        let idx = self.views.len();
        self.views.push(BufferView {
            buffer: 0,
            byte_offset,
            byte_length,
            target,
        });
        idx
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bin_packer_aligns_views_to_four_bytes_and_computes_bounds() {
        let mut packer = BinPacker::default();
        let v0 = packer.push_image_view(&[1, 2, 3]);
        assert_eq!(v0, 0);
        assert_eq!(packer.bytes.len(), 4);

        let acc = packer.push_positions(&[[-1.0, 2.0, 0.5], [3.0, -4.0, 1.5]]);
        assert_eq!(acc, 0);
        assert_eq!(packer.accessors[0].min, Some(vec![-1.0, -4.0, 0.5]));
        assert_eq!(packer.accessors[0].max, Some(vec![3.0, 2.0, 1.5]));
        assert_eq!(packer.views[1].byte_offset, 4);
    }
}
