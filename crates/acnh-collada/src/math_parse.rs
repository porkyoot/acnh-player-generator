//! Whitespace-delimited numeric array parsers, matrix conversion, and weight normalization.

use glam::Mat4;

use crate::types::ColladaError;

/// Parses whitespace-separated `f32` scalars.
///
/// # Errors
///
/// Returns [`ColladaError::InvalidFloat`] if any token is not a valid float.
pub fn parse_f32_list(text: &str) -> Result<Vec<f32>, ColladaError> {
    text.split_whitespace()
        .map(|tok| tok.parse::<f32>().map_err(|_| ColladaError::InvalidFloat))
        .collect()
}

/// Parses whitespace-separated `usize` indices.
///
/// # Errors
///
/// Returns [`ColladaError::InvalidInt`] if any token is not a valid unsigned integer.
pub fn parse_usize_list(text: &str) -> Result<Vec<usize>, ColladaError> {
    text.split_whitespace()
        .map(|tok| tok.parse::<usize>().map_err(|_| ColladaError::InvalidInt))
        .collect()
}

/// Converts a 16-float COLLADA row-major matrix slice into a column-major [`Mat4`].
///
/// # Errors
///
/// Returns [`ColladaError::MatrixLength`] if `floats.len() != 16`.
pub fn mat4_from_row_major(floats: &[f32]) -> Result<Mat4, ColladaError> {
    let arr: [f32; 16] = floats
        .try_into()
        .map_err(|_| ColladaError::MatrixLength(floats.len()))?;
    Ok(Mat4::from_cols_array(&arr).transpose())
}

/// Selects up to the 4 strongest bone influences and normalizes their weights to sum to `1.0`.
#[must_use]
pub fn normalize_weights_4(influences: &[(u16, f32)]) -> ([u16; 4], [f32; 4]) {
    let mut filtered: Vec<(u16, f32)> = influences
        .iter()
        .copied()
        .filter(|&(_, w)| w > 1e-6)
        .collect();
    if filtered.is_empty() {
        return ([0, 0, 0, 0], [1.0, 0.0, 0.0, 0.0]);
    }
    filtered.sort_by(|a, b| b.1.total_cmp(&a.1));
    filtered.truncate(4);

    let sum: f32 = filtered.iter().map(|&(_, w)| w).sum();
    let mut joints = [0_u16; 4];
    let mut weights = [0.0_f32; 4];
    for (idx, &(joint, weight)) in filtered.iter().enumerate() {
        joints[idx] = joint;
        weights[idx] = weight / sum;
    }
    (joints, weights)
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;

    #[test]
    fn numeric_lists_and_row_major_matrix_parse_accurately() -> Result<(), ColladaError> {
        assert_eq!(parse_f32_list("1.5 -2.0 3E-01")?, vec![1.5, -2.0, 0.3]);
        assert_eq!(parse_usize_list("0 12 42")?, vec![0, 12, 42]);
        assert_eq!(
            parse_f32_list("oops").err(),
            Some(ColladaError::InvalidFloat)
        );
        assert_eq!(parse_usize_list("-1").err(), Some(ColladaError::InvalidInt));
        assert_eq!(
            mat4_from_row_major(&[1.0, 2.0]).err(),
            Some(ColladaError::MatrixLength(2))
        );

        let row_major = [
            1.0, 0.0, 0.0, 3.0, //
            0.0, 1.0, 0.0, 4.0, //
            0.0, 0.0, 1.0, -5.0, //
            0.0, 0.0, 0.0, 1.0,
        ];
        let mat = mat4_from_row_major(&row_major)?;
        let pt = mat.transform_point3(Vec3::ZERO);
        assert!((pt - Vec3::new(3.0, 4.0, -5.0)).length() < 1e-6);
        Ok(())
    }

    #[test]
    fn normalize_weights_4_sorts_truncates_and_normalizes() {
        assert_eq!(
            normalize_weights_4(&[(3, 1e-6)]),
            ([0, 0, 0, 0], [1.0, 0.0, 0.0, 0.0])
        );

        let (j, w) = normalize_weights_4(&[(2, 0.2), (5, 1.0), (1, 0.4), (8, 0.4), (9, 0.1)]);
        assert_eq!(j, [5, 1, 8, 2]);
        let total: f32 = w.iter().sum();
        assert!((total - 1.0).abs() < 1e-6);
        assert!((w[0] - 0.5).abs() < 1e-6);
        assert!(w[2] > w[3]);
    }
}
