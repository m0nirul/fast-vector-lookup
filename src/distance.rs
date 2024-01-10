//! Defines traits and implementations for various distance metrics between vectors.

use crate::data::Vector; // Import the Vector type alias

/// A trait for calculating the distance or similarity between two vectors.
pub trait Metric {
    /// Calculates the distance between two vectors.
    /// The input vectors are expected to have the same dimension.
    ///
    /// Returns `f32::NAN` if vectors have different dimensions.
    fn distance(&self, v1: &Vector, v2: &Vector) -> f32;

    /// Calculates the similarity between two vectors.
    /// For distance metrics, similarity is often `1.0 / (1.0 + distance)`.
    /// For similarity metrics (like cosine similarity), it's the direct similarity score.
    fn similarity(&self, v1: &Vector, v2: &Vector) -> f32;
}

/// Euclidean distance metric.
pub struct Euclidean;

impl Metric for Euclidean {
    fn distance(&self, v1: &Vector, v2: &Vector) -> f32 {
        if v1.len() != v2.len() {
            return f32::NAN;
        }

        let sum_sq_diff: f32 = v1
            .iter()
            .zip(v2.iter())
            .map(|(&a, &b)| (a - b).powi(2))
            .sum();
        sum_sq_diff.sqrt()
    }

    fn similarity(&self, v1: &Vector, v2: &Vector) -> f32 {
        // For distance metrics, similarity is often 1 / (1 + distance)
        1.0 / (1.0 + self.distance(v1, v2))
    }
}

/// Cosine similarity metric.
///
/// Note: Cosine similarity is a similarity measure, not a distance.
/// A higher value means more similar (max 1.0 for identical non-zero vectors).
pub struct CosineSimilarity;

impl Metric for CosineSimilarity {
    fn distance(&self, v1: &Vector, v2: &Vector) -> f32 {
        // For similarity metrics, distance can be defined as 1 - similarity.
        // This makes 0 distance = 1 similarity, and 1 distance = 0 similarity.
        1.0 - self.similarity(v1, v2)
    }

    fn similarity(&self, v1: &Vector, v2: &Vector) -> f32 {
        if v1.len() != v2.len() {
            return f32::NAN;
        }
        if v1.is_empty() || v2.is_empty() {
            // Handle zero-length vectors appropriately, often considered 0 similarity or NaN
            return 0.0;
        }

        let dot_product: f32 = v1.iter().zip(v2.iter()).map(|(&a, &b)| a * b).sum();
        let magnitude_v1: f32 = v1.iter().map(|&x| x * x).sum::<f32>().sqrt();
        let magnitude_v2: f32 = v2.iter().map(|&x| x * x).sum::<f32>().sqrt();

        if magnitude_v1 == 0.0 || magnitude_v2 == 0.0 {
            // Handle zero vectors. If one or both are zero vectors, cosine similarity is typically undefined or 0.
            // Returning 0.0 here, which implies no similarity.
            return 0.0;
        }

        dot_product / (magnitude_v1 * magnitude_v2)
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    const EPSILON: f32 = 1e-6;

    #[test]
    fn test_euclidean_distance() {
        let e = Euclidean;
        let v1 = vec![1.0, 2.0];
        let v2 = vec![4.0, 6.0];
        assert!((e.distance(&v1, &v2) - 5.0).abs() < EPSILON); // sqrt((4-1)^2 + (6-2)^2) = sqrt(3^2 + 4^2) = sqrt(9+16) = sqrt(25) = 5

        let v3 = vec![0.0, 0.0];
        let v4 = vec![0.0, 0.0];
        assert!((e.distance(&v3, &v4) - 0.0).abs() < EPSILON);

        let v5 = vec![1.0, 2.0, 3.0];
        let v6 = vec![1.0, 2.0]; // Mismatched dimension
        assert!(e.distance(&v5, &v6).is_nan());
    }

    #[test]
    fn test_euclidean_similarity() {
        let e = Euclidean;
        let v1 = vec![1.0, 2.0];
        let v2 = vec![4.0, 6.0];
        let dist = e.distance(&v1, &v2);
        assert!((e.similarity(&v1, &v2) - (1.0 / (1.0 + dist))).abs() < EPSILON);
    }

    #[test]
    fn test_cosine_similarity() {
        let c = CosineSimilarity;
        let v1 = vec![1.0, 1.0];
        let v2 = vec![2.0, 2.0];
        assert!((c.similarity(&v1, &v2) - 1.0).abs() < EPSILON); // Identical direction

        let v3 = vec![1.0, 0.0];
        let v4 = vec![0.0, 1.0];
        assert!((c.similarity(&v3, &v4) - 0.0).abs() < EPSILON); // Orthogonal

        let v5 = vec![1.0, 1.0];
        let v6 = vec![-1.0, -1.0];
        assert!((c.similarity(&v5, &v6) - (-1.0)).abs() < EPSILON); // Opposite direction

        let v7 = vec![1.0, 2.0, 3.0];
        let v8 = vec![1.0, 2.0]; // Mismatched dimension
        assert!(c.similarity(&v7, &v8).is_nan());

        let v9 = vec![0.0, 0.0];
        let v10 = vec![1.0, 2.0];
        assert!((c.similarity(&v9, &v10) - 0.0).abs() < EPSILON); // Zero vector
    }

    #[test]
    fn test_cosine_distance() {
        let c = CosineSimilarity;
        let v1 = vec![1.0, 1.0];
        let v2 = vec![2.0, 2.0];
        let sim = c.similarity(&v1, &v2);
        assert!((c.distance(&v1, &v2) - (1.0 - sim)).abs() < EPSILON);
    }
}
