//! Provides functions for calculating various distance and similarity metrics between vectors.

use crate::data::Vector;

/// Represents the available distance/similarity metrics.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Metric {
    /// Euclidean distance, standard L2 norm.
    Euclidean,
    /// Cosine similarity, indicating the angle between vectors. Converted to distance (1 - similarity).
    Cosine,
    // Add more metrics as needed
}

/// Calculates the Euclidean distance (L2 norm) between two vectors.
/// Panics if vectors have different dimensions.
pub fn euclidean_distance(a: &Vector, b: &Vector) -> f32 {
    if a.len() != b.len() {
        panic!("Vectors must have the same dimension for Euclidean distance");
    }
    a.iter()
        .zip(b.iter())
        .map(|(x, y)| (x - y).powi(2))
        .sum::<f32>()
        .sqrt()
}

/// Calculates the Cosine similarity between two vectors.
/// Panics if vectors have different dimensions.
/// Returns 0.0 if either vector has zero magnitude.
pub fn cosine_similarity(a: &Vector, b: &Vector) -> f32 {
    if a.len() != b.len() {
        panic!("Vectors must have the same dimension for Cosine similarity");
    }
    let dot_product: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
    let mag_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let mag_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();

    if mag_a == 0.0 || mag_b == 0.0 {
        return 0.0; // Handle zero vectors gracefully
    }
    dot_product / (mag_a * mag_b)
}

/// Calculates the distance between two vectors based on the specified metric.
/// For similarity metrics (e.g., Cosine), it converts the similarity score
/// into a distance score (e.g., 1 - similarity) so that smaller values
/// consistently represent closer vectors.
pub fn calculate_distance(metric: Metric, a: &Vector, b: &Vector) -> f32 {
    match metric {
        Metric::Euclidean => euclidean_distance(a, b),
        Metric::Cosine => 1.0 - cosine_similarity(a, b), // Convert similarity to distance
    }
}
