//! `fast-vector-lookup` is a library for quickly finding similar vectors in a dataset.

pub mod data;
pub mod distance;

use std::{error::Error, path::Path};
use crate::{data::{Vector, VectorRecord}, distance::Metric};

/// The main data structure for storing and querying a collection of vectors.
/// Provides methods for loading data and finding the top-k most similar vectors.
#[derive(Debug, Default)]
pub struct VectorStore {
    vectors: Vec<VectorRecord>,
}

impl VectorStore {
    /// Creates a new, empty `VectorStore`.
    pub fn new() -> Self {
        VectorStore { vectors: Vec::new() }
    }

    /// Loads vectors from a CSV file into the store.
    /// The `path` specifies the location of the CSV file.
    /// Each line in the CSV is expected to be a vector of float values.
    pub fn load_from_csv<P: AsRef<Path>>(&mut self, path: P) -> Result<(), Box<dyn Error>> {
        let loaded_vectors = data::load_vectors_from_csv(path.as_ref())?;
        self.vectors = loaded_vectors;
        Ok(())
    }

    /// Queries the `VectorStore` for the `k` most similar vectors to the `query_vector`.
    ///
    /// # Arguments
    /// * `query_vector` - The vector to find similarities for.
    /// * `metric` - The `Metric` to use for calculating similarity/distance.
    /// * `k` - The number of top similar results to return.
    ///
    /// # Returns
    /// A `Vec` of tuples, where each tuple contains the `id` of the similar vector
    /// and its calculated `distance` to the `query_vector`.
    /// Results are sorted by distance in ascending order (closest first).
    pub fn query_top_k(
        &self,
        query_vector: &Vector,
        metric: Metric,
        k: usize,
    ) -> Vec<(usize, f32)> {
        if self.vectors.is_empty() {
            return Vec::new();
        }
        if k == 0 {
            return Vec::new();
        }

        let mut distances: Vec<(usize, f32)> = self.vectors.iter()
            .map(|record| {
                let dist = distance::calculate_distance(metric, query_vector, &record.vector);
                (record.id, dist)
            })
            .collect();

        // Sort by distance in ascending order (smaller distance is better)
        distances.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));

        distances.into_iter().take(k).collect()
    }

    /// Returns the number of vectors currently stored.
    pub fn len(&self) -> usize {
        self.vectors.len()
    }

    /// Returns `true` if the store contains no vectors.
    pub fn is_empty(&self) -> bool {
        self.vectors.is_empty()
    }
}
