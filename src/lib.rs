//! Core library for fast-vector-lookup.
//! Provides vector type definitions, distance metrics, and data structures for efficient lookup.

pub mod distance;

/// A type alias for a vector, represented as a `Vec` of `f32`s.
/// This can be replaced with a more sophisticated struct if needed in the future.
pub type Vector = Vec<f32>;

// Re-export key components for convenient access from other modules (e.g., `main.rs`).
pub use distance::{DistanceMetric, EuclideanDistance};
