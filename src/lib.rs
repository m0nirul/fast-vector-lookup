//! Core library for fast-vector-lookup, handling data loading, storage, and similarity search.

pub mod distance; // Make the distance module public

use anyhow::{anyhow, Result};
use std::{fs::File, path::Path};
use csv::{ReaderBuilder, StringRecord};
use distance::{Metric, cosine_similarity, euclidean_distance};

/// Represents a single vector entry with its original index and data.
#[derive(Debug, Clone, PartialEq)]
pub struct VectorData {
    pub id: usize,
    pub data: Vec<f32>,
}

/// Stores a collection of vectors and provides methods for similarity lookup.
#[derive(Debug)]
pub struct VectorStore {
    pub vectors: Vec<VectorData>,
    pub dimension: usize,
}

impl VectorStore {
    /// Creates a new `VectorStore` from a collection of vectors.
    ///
    /// # Arguments
    /// * `vectors` - A vector of `VectorData` instances.
    ///
    /// # Returns
    /// A `Result` containing the `VectorStore` or an `anyhow::Error` if vectors are empty
    /// or have inconsistent dimensions.
    pub fn new(vectors: Vec<VectorData>) -> Result<Self> {
        if vectors.is_empty() {
            return Err(anyhow!("Cannot create VectorStore from empty vector list."));
        }
        let dimension = vectors[0].data.len();
        if dimension == 0 {
            return Err(anyhow!("Vectors must have at least one dimension."));
        }

        for (i, vec_data) in vectors.iter().enumerate() {
            if vec_data.data.len() != dimension {
                return Err(anyhow!("Vector at index {} has inconsistent dimension. Expected {}, got {}", i, dimension, vec_data.len()));
            }
        }

        Ok(Self { vectors, dimension })
    }

    /// Loads vectors from a CSV file. Each row is expected to be a vector of f32 values.
    ///
    /// # Arguments
    /// * `path` - The path to the CSV file.
    ///
    /// # Returns
    /// A `Result` containing a new `VectorStore` or an `anyhow::Error`.
    pub fn load_from_csv<P: AsRef<Path>>(path: P) -> Result<Self> {
        let file = File::open(path)?;
        let mut rdr = ReaderBuilder::new()
            .has_headers(false) // Assuming no header row for now
            .from_reader(file);

        let mut vectors = Vec::new();
        for (idx, result) in rdr.records().enumerate() {
            let record: StringRecord = result?;
            let mut data = Vec::new();
            for field in record.iter() {
                let val: f32 = field.parse()
                    .map_err(|e| anyhow!("Failed to parse '{}' as f32 in row {}: {}", field, idx + 1, e))?;
                data.push(val);
            }
            if data.is_empty() {
                return Err(anyhow!("Row {} contains an empty vector. All vectors must have data.", idx + 1));
            }
            vectors.push(VectorData { id: idx, data });
        }

        VectorStore::new(vectors)
    }

    /// Queries the `VectorStore` for the top `k` most similar vectors to the `query_vector`.
    ///
    /// # Arguments
    /// * `query_vector` - The vector to search for similarity.
    /// * `metric` - The distance/similarity metric to use.
    /// * `k` - The number of top similar results to retrieve.
    ///
    /// # Returns
    /// A `Result` containing a vector of `(VectorData, f32)` tuples, where `f32` is the
    /// similarity score (or distance, depending on metric).
    pub fn query(&self, query_vector: &[f32], metric: Metric, k: usize) -> Result<Vec<(VectorData, f32)>> {
        if query_vector.len() != self.dimension {
            return Err(anyhow!(
                "Query vector dimension mismatch. Expected {}, got {}",
                self.dimension,
                query_vector.len()
            ));
        }

        let mut similarities: Vec<(VectorData, f32)> = Vec::new();

        for vector_data in &self.vectors {
            let score = match metric {
                Metric::Cosine => cosine_similarity(query_vector, &vector_data.data)?,
                Metric::Euclidean => {
                    let dist = euclidean_distance(query_vector, &vector_data.data)?;
                    // For Euclidean, lower is better. We keep it as distance for sorting consistency,
                    // and the main.rs will interpret it.
                    dist
                },
            };
            similarities.push((vector_data.clone(), score));
        }

        // Sort based on metric
        match metric {
            Metric::Cosine => {
                // Higher cosine similarity means more similar
                similarities.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
            },
            Metric::Euclidean => {
                // Lower Euclidean distance means more similar
                similarities.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
            },
        }

        // Return top K
        Ok(similarities.into_iter().take(k).collect())
    }

    /// Helper to parse a comma-separated string of floats into a `Vec<f32>`.
    pub fn parse_vector_string(s: &str) -> Result<Vec<f32>> {
        if s.trim().is_empty() {
            return Err(anyhow!("Vector string cannot be empty."));
        }
        s.split(',')
            .map(|s| s.trim().parse::<f32>().map_err(|e| anyhow!("Failed to parse vector component '{}': {}", s, e)))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vector_store_new() -> Result<()> {
        let v1 = VectorData { id: 0, data: vec![1.0, 2.0] };
        let v2 = VectorData { id: 1, data: vec![3.0, 4.0] };
        let vectors = vec![v1.clone(), v2.clone()];
        let store = VectorStore::new(vectors.clone())?;
        assert_eq!(store.vectors.len(), 2);
        assert_eq!(store.dimension, 2);

        // Test inconsistent dimensions
        let v3_bad = VectorData { id: 2, data: vec![1.0, 2.0, 3.0] };
        let bad_vectors = vec![v1.clone(), v3_bad];
        assert!(VectorStore::new(bad_vectors).is_err());

        // Test empty vectors
        assert!(VectorStore::new(vec![]).is_err());
        assert!(VectorStore::new(vec![VectorData { id: 0, data: vec![] }]).is_err());

        Ok(())
    }

    #[test]
    fn test_vector_store_load_from_csv() -> Result<()> {
        let csv_content = "1.0,2.0\n3.0,4.0\n5.0,6.0";
        let mut temp_file = tempfile::NamedTempFile::new()?;
        std::io::write_all(temp_file.as_file_mut(), csv_content.as_bytes())?;
        let path = temp_file.path();

        let store = VectorStore::load_from_csv(path)?;
        assert_eq!(store.vectors.len(), 3);
        assert_eq!(store.dimension, 2);
        assert_eq!(store.vectors[0].data, vec![1.0, 2.0]);
        assert_eq!(store.vectors[2].data, vec![5.0, 6.0]);

        // Test invalid CSV (non-numeric data)
        let bad_csv_content = "1.0,2.0\n3.0,abc\n5.0,6.0";
        std::io::write_all(temp_file.as_file_mut(), bad_csv_content.as_bytes())?;
        let bad_path = temp_file.path();
        assert!(VectorStore::load_from_csv(bad_path).is_err());

        Ok(())
    }

    #[test]
    fn test_vector_store_query_cosine() -> Result<()> {
        let v1 = VectorData { id: 0, data: vec![1.0, 1.0] };
        let v2 = VectorData { id: 1, data: vec![2.0, 2.0] }; // Same direction as v1, score 1.0
        let v3 = VectorData { id: 2, data: vec![1.0, 0.0] }; // Orthogonal to (0,1), cosine ~0.707 to v1
        let v4 = VectorData { id: 3, data: vec![-1.0, -1.0] }; // Opposite to v1, score -1.0
        let vectors = vec![v1.clone(), v2.clone(), v3.clone(), v4.clone()];
        let store = VectorStore::new(vectors)?;

        let query_vec = vec![1.0, 1.0]; // Query is identical to v1, same direction as v2
        let results = store.query(&query_vec, Metric::Cosine, 3)?;

        assert_eq!(results.len(), 3);
        // v1 and v2 should be top, then v3
        // Due to floating point arithmetic, v1 and v2 might flip order if their scores are identical.
        // We check for expected IDs and scores.
        let expected_ids: Vec<usize> = results.iter().map(|(v, _)| v.id).collect();
        assert!(expected_ids.contains(&0) && expected_ids.contains(&1));
        assert_eq!(results[2].0.id, 2);

        assert!((results[0].1 - 1.0).abs() < 1e-6 || (results[1].1 - 1.0).abs() < 1e-6);
        assert!((results[2].1 - 0.70710677).abs() < 1e-6); // cos(45 deg) = 1/sqrt(2)

        Ok(())
    }

    #[test]
    fn test_vector_store_query_euclidean() -> Result<()> {
        let v1 = VectorData { id: 0, data: vec![0.0, 0.0] };
        let v2 = VectorData { id: 1, data: vec![1.0, 0.0] };
        let v3 = VectorData { id: 2, data: vec![0.0, 1.0] };
        let v4 = VectorData { id: 3, data: vec![3.0, 4.0] };
        let vectors = vec![v1.clone(), v2.clone(), v3.clone(), v4.clone()];
        let store = VectorStore::new(vectors)?;

        let query_vec = vec![0.0, 0.0]; // Query is identical to v1
        let results = store.query(&query_vec, Metric::Euclidean, 3)?;V

        assert_eq!(results.len(), 3);
        // v1 should be top (distance 0), then v2/v3 (distance 1)
        assert_eq!(results[0].0.id, 0);
        assert!((results[0].1 - 0.0).abs() < 1e-6);
        // Order of v2 and v3 might vary depending on internal sort stability for equal values
        let ids: Vec<usize> = results.iter().skip(1).map(|(v, _)| v.id).collect();
        assert!(ids.contains(&1) && ids.contains(&2));
        assert!((results[1].1 - 1.0).abs() < 1e-6);
        assert!((results[2].1 - 1.0).abs() < 1e-6);

        Ok(())
    }

    #[test]
    fn test_parse_vector_string() -> Result<()> {
        let parsed = VectorStore::parse_vector_string("1.0,2.5,-3.0")?;
        assert_eq!(parsed, vec![1.0, 2.5, -3.0]);

        let parsed_with_spaces = VectorStore::parse_vector_string(" 1.0 , 2.5 , -3.0 ")?;
        assert_eq!(parsed_with_spaces, vec![1.0, 2.5, -3.0]);

        assert!(VectorStore::parse_vector_string("1.0,abc,3.0").is_err());
        assert!(VectorStore::parse_vector_string("").is_err());
        assert!(VectorStore::parse_vector_string(" ").is_err());

        Ok(())
    }
}
