//! Core data structures for representing vectors and datasets.

pub type Vector = Vec<f32>;

/// A collection of vectors, representing a dataset.
#[derive(Debug, Clone, PartialEq)]
pub struct Dataset {
    vectors: Vec<Vector>,
    dimension: usize,
    // Optional labels/names for each vector, useful for CSV input
    labels: Option<Vec<String>>,
}

impl Dataset {
    /// Creates a new `Dataset` from a collection of vectors.
    ///
    /// Returns an error if the input vector list is empty or if vectors have inconsistent dimensions.
    pub fn new(vectors: Vec<Vector>) -> Result<Self, String> {
        if vectors.is_empty() {
            return Err("Cannot create a dataset from an empty list of vectors.".into());
        }

        let first_dim = vectors[0].len();
        if first_dim == 0 {
            return Err("Vectors cannot have zero dimension.".into());
        }

        for (i, vec) in vectors.iter().enumerate() {
            if vec.len() != first_dim {
                return Err(format!(
                    "Vector at index {} has inconsistent dimension ({} vs expected {})",
                    i,
                    vec.len(),
                    first_dim
                ));
            }
        }

        Ok(Dataset {
            vectors,
            dimension: first_dim,
            labels: None, // Labels can be set later or during loading
        })
    }

    /// Creates a new `Dataset` with optional labels.
    ///
    /// Ensures that the number of labels matches the number of vectors if labels are provided.
    pub fn new_with_labels(vectors: Vec<Vector>, labels: Option<Vec<String>>) -> Result<Self, String> {
        let mut dataset = Self::new(vectors)?;
        if let Some(lbls) = &labels {
            if lbls.len() != dataset.vectors.len() {
                return Err(format!(
                    "Number of labels ({}) does not match number of vectors ({})",
                    lbls.len(),
                    dataset.vectors.len()
                ));
            }
        }
        dataset.labels = labels;
        Ok(dataset)
    }

    /// Returns the number of vectors in the dataset.
    pub fn len(&self) -> usize {
        self.vectors.len()
    }

    /// Returns true if the dataset contains no vectors.
    pub fn is_empty(&self) -> bool {
        self.vectors.is_empty()
    }

    /// Returns a reference to the vector at the given index.
    pub fn get_vector(&self, index: usize) -> Option<&Vector> {
        self.vectors.get(index)
    }

    /// Returns the dimension of the vectors in the dataset.
    pub fn dimension(&self) -> usize {
        self.dimension
    }

    /// Returns an iterator over the vectors in the dataset.
    pub fn iter_vectors(&self) -> std::slice::Iter<'_, Vector> {
        self.vectors.iter()
    }

    /// Returns an optional reference to the label of the vector at the given index.
    pub fn get_label(&self, index: usize) -> Option<&str> {
        self.labels.as_ref().and_then(|l| l.get(index).map(|s| s.as_str()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_dataset_success() {
        let vectors = vec![vec![1.0, 2.0], vec![3.0, 4.0]];
        let dataset = Dataset::new(vectors.clone()).unwrap();
        assert_eq!(dataset.len(), 2);
        assert_eq!(dataset.dimension(), 2);
        assert_eq!(dataset.get_vector(0), Some(&vec![1.0, 2.0]));
        assert!(dataset.labels.is_none());
    }

    #[test]
    fn test_new_dataset_empty_vectors() {
        let vectors: Vec<Vector> = Vec::new();
        let error = Dataset::new(vectors).unwrap_err();
        assert_eq!(error, "Cannot create a dataset from an empty list of vectors.");
    }

    #[test]
    fn test_new_dataset_inconsistent_dimension() {
        let vectors = vec![vec![1.0, 2.0], vec![3.0, 4.0, 5.0]];
        let error = Dataset::new(vectors).unwrap_err();
        assert_eq!(
            error,
            "Vector at index 1 has inconsistent dimension (3 vs expected 2)"
        );
    }

    #[test]
    fn test_new_dataset_zero_dimension() {
        let vectors = vec![vec![]];
        let error = Dataset::new(vectors).unwrap_err();
        assert_eq!(error, "Vectors cannot have zero dimension.");
    }

    #[test]
    fn test_new_with_labels_success() {
        let vectors = vec![vec![1.0, 2.0], vec![3.0, 4.0]];
        let labels = Some(vec!["A".to_string(), "B".to_string()]);
        let dataset = Dataset::new_with_labels(vectors.clone(), labels.clone()).unwrap();
        assert_eq!(dataset.len(), 2);
        assert_eq!(dataset.get_label(0), Some("A"));
        assert_eq!(dataset.get_label(1), Some("B"));
    }

    #[test]
    fn test_new_with_labels_mismatch() {
        let vectors = vec![vec![1.0, 2.0], vec![3.0, 4.0]];
        let labels = Some(vec!["A".to_string()]);
        let error = Dataset::new_with_labels(vectors, labels).unwrap_err();
        assert_eq!(
            error,
            "Number of labels (1) does not match number of vectors (2)"
        );
    }
}
