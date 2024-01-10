//! fast-vector-lookup library
//! 
//! Provides core functionalities for vector operations and similarity search.

pub mod distance;
pub mod data; // Declare the new data module

// Re-export core types for easier access
pub use data::{Dataset, Vector};
pub use distance::Metric; // Assuming Metric is the main trait in distance.rs
