//! Defines distance metrics and related utilities.

use anyhow::{anyhow, Result};

/// Represents the available distance/similarity metrics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Metric {
    /// Cosine similarity, often used for text embeddings. Higher values mean more similar.
    Cosine,
    /// Euclidean distance, measures the straight-line distance between two points. Lower values mean more similar.
    Euclidean,
    // Add more metrics here as needed
}

impl std::str::FromStr for Metric {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "cosine" => Ok(Metric::Cosine),
            "euclidean" => Ok(Metric::Euclidean),
            _ => Err(anyhow!("Unknown metric: {}. Supported: 'cosine', 'euclidean'", s)),
        }
    }
}

/// Calculates the cosine similarity between two vectors.
///
/// Returns a value between -1.0 and 1.0, where 1.0 means identical.
/// Handles zero vectors by returning 0.0 similarity.
pub fn cosine_similarity(v1: &[f32], v2: &[f32]) -> Result<f32> {
    if v1.len() != v2.len() {
        return Err(anyhow!("Vectors must have the same dimension for cosine similarity. Got {} and {}", v1.len(), v2.len()));
    }
    if v1.is_empty() {
        return Err(anyhow!("Cannot calculate cosine similarity for empty vectors."));
    }

    let dot_product: f32 = v1.iter().zip(v2.iter()).map(|(&a, &b)| a * b).sum();
    let mag_v1: f32 = v1.iter().map(|&x| x * x).sum::<f32>().sqrt();
    let mag_v2: f32 = v2.iter().map(|&x| x * x).sum::<f32>().sqrt();

    if mag_v1 == 0.0 || mag_v2 == 0.0 {
        // If one or both vectors are zero vectors, cosine similarity is typically undefined.
        // We return 0.0 for practical purposes, implying no directional similarity.
        Ok(0.0)
    } else {
        Ok(dot_product / (mag_v1 * mag_v2))
    }
}

/// Calculates the Euclidean distance between two vectors.
///
/// Returns a non-negative value, where 0.0 means identical.
pub fn euclidean_distance(v1: &[f32], v2: &[f32]) -> Result<f32> {
    if v1.len() != v2.len() {
        return Err(anyhow!("Vectors must have the same dimension for Euclidean distance. Got {} and {}", v1.len(), v2.len()));
    }
    if v1.is_empty() {
        return Err(anyhow!("Cannot calculate Euclidean distance for empty vectors."));
    }

    let squared_diff_sum: f32 = v1.iter().zip(v2.iter())
        .map(|(&a, &b)| {
            let diff = a - b;
            diff * diff
        })
        .sum();

    Ok(squared_diff_sum.sqrt())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPSILON: f32 = 1e-6;

    #[test]
    fn test_cosine_similarity() -> Result<()> {
        let v1 = vec![1.0, 1.0];
        let v2 = vec![2.0, 2.0];
        let v3 = vec![1.0, 0.0];
        let v4 = vec![0.0, 1.0];
        let v5 = vec![-1.0, -1.0];
        let v_zero = vec![0.0, 0.0];

        // Identical direction
        assert!((cosine_similarity(&v1, &v2)? - 1.0).abs() < EPSILON);
        // Orthogonal
        assert!((cosine_similarity(&v3, &v4)? - 0.0).abs() < EPSILON);
        // Opposite direction
        assert!((cosine_similarity(&v1, &v5)? - (-1.0)).abs() < EPSILON);
        // Zero vector handling
        assert!((cosine_similarity(&v1, &v_zero)? - 0.0).abs() < EPSILON);
        assert!((cosine_similarity(&v_zero, &v_zero)? - 0.0).abs() < EPSILON); // Both zero

        Ok(())
    }

    #[test]
    fn test_euclidean_distance() -> Result<()> {
        let v1 = vec![1.0, 1.0];
        let v2 = vec![1.0, 1.0];
        let v3 = vec![4.0, 5.0];
        let v4 = vec![0.0, 0.0];
        let v5 = vec![3.0, 4.0];

        // Identical
        assert!((euclidean_distance(&v1, &v2)? - 0.0).abs() < EPSILON);
        // Simple distance
        assert!((euclidean_distance(&v1, &v3)? - 5.0).abs() < EPSILON); // sqrt((4-1)^2 + (5-1)^2) = sqrt(9+16) = sqrt(25) = 5
        assert!((euclidean_distance(&v4, &v5)? - 5.0).abs() < EPSILON); // sqrt(3^2 + 4^2) = sqrt(9+16) = 5
        
        Ok(())
    }

    #[test]
    fn test_metric_from_str() -> Result<()> {
        assert_eq!(Metric::from_str("cosine")?, Metric::Cosine);
        assert_eq!(Metric::from_str("COSINE")?, Metric::Cosine);
        assert_eq!(Metric::from_str("euclidean")?, Metric::Euclidean);
        assert!(Metric::from_str("unknown").is_err());
        Ok(())
    }
}
