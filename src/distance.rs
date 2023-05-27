//! This module defines traits and implementations for various distance metrics.

/// A trait for calculating the distance or similarity between two vectors.
/// Implementations should handle different metrics like Euclidean, Cosine, etc.
pub trait DistanceMetric {
    /// Calculates the distance between two vectors.
    ///
    /// Panics if the vectors have different dimensions.
    fn calculate(&self, v1: &[f32], v2: &[f32]) -> f32;
}

/// Implements the Euclidean distance metric.
///
/// Euclidean distance is the straight-line distance between two points in Euclidean space.
pub struct EuclideanDistance;

impl DistanceMetric for EuclideanDistance {
    fn calculate(&self, v1: &[f32], v2: &[f32]) -> f32 {
        if v1.len() != v2.len() {
            panic!("Vectors must have the same dimension");
        }

        let sum_sq_diff: f32 = v1.iter()
            .zip(v2.iter())
            .map(|(a, b)| (a - b).powi(2))
            .sum();
        
        sum_sq_diff.sqrt()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_euclidean_distance() {
        let v1 = vec![1.0, 2.0, 3.0];
        let v2 = vec![4.0, 5.0, 6.0];
        let expected_distance = (3.0_f32.powi(2) + 3.0_f32.powi(2) + 3.0_f32.powi(2)).sqrt(); // sqrt(9+9+9) = sqrt(27)
        assert_eq!(EuclideanDistance.calculate(&v1, &v2), expected_distance);

        let v3 = vec![0.0, 0.0];
        let v4 = vec![0.0, 0.0];
        assert_eq!(EuclideanDistance.calculate(&v3, &v4), 0.0);

        let v5 = vec![1.0, 0.0];
        let v6 = vec![0.0, 0.0];
        assert_eq!(EuclideanDistance.calculate(&v5, &v6), 1.0);
    }

    #[test]
    #[should_panic(expected = "Vectors must have the same dimension")]
    fn test_euclidean_distance_panic_on_dimension_mismatch() {
        let v1 = vec![1.0, 2.0];
        let v2 = vec![1.0, 2.0, 3.0];
        EuclideanDistance.calculate(&v1, &v2);
    }
}
