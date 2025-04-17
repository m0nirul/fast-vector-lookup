#![deny(clippy::all)]
#![deny(missing_docs)]

pub mod data;
pub mod distance;

/// Represents a collection of vectors and their associated metadata.
pub struct VectorDataset {
    pub vectors: Vec<Vec<f32>>,
    pub dimensions: usize,
}

impl VectorDataset {
    /// Creates a new `VectorDataset` from a list of vectors.
    /// Returns an error if the input vector list is empty or if vectors have inconsistent dimensions.
    pub fn new(vectors: Vec<Vec<f32>>) -> Result<Self, String> {
        if vectors.is_empty() {
            return Err("Dataset cannot be empty".to_string());
        }
        let dimensions = vectors[0].len();
        if vectors.iter().any(|v| v.len() != dimensions) {
            return Err("All vectors must have the same dimension".to_string());
        }
        Ok(Self { vectors, dimensions })
    }

    /// Queries the dataset for the top-k most similar vectors to a given query vector.
    /// Returns a list of (vector_index, similarity_score) pairs.
    pub fn query_top_k(
        &self,
        _query_vector: &[f32],
        _k: usize,
        _metric: &dyn distance::Metric,
    ) -> Vec<(usize, f32)> {
        // Placeholder implementation for now
        // In a real scenario, this would involve calculating distances for all vectors
        // and sorting/selecting the top k.
        vec![]
    }
}

// Re-export common traits/types for easier access from main.rs
pub use distance::Metric;
pub use distance::CosineSimilarity;
pub use distance::EuclideanDistance;
// Assuming data.rs has a function for loading
// pub use data::load_vectors;
