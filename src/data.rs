use std::{
    error::Error,
    fs::File,
    io::{self, BufRead},
    path::Path,
    str::FromStr,
};

/// Type alias for a vector, represented as a `Vec` of `f32`.
pub type Vector = Vec<f32>;

/// Represents a single vector record, including its original ID and the vector data.
#[derive(Debug, Clone)]
pub struct VectorRecord {
    pub id: usize,
    pub vector: Vector,
}

/// Parses a single line from a CSV file into a `Vector`.
/// Assumes comma-separated float values.
/// Returns `None` if parsing fails for any value.
pub fn parse_csv_line(line: &str) -> Option<Vector> {
    let parts: Option<Vec<f32>> = line
        .split(',')
        .map(|s| f32::from_str(s.trim()).ok())
        .collect();
    parts
}

/// Loads vectors from a CSV file.
/// Each line in the file is expected to be a comma-separated list of float values
/// representing a vector. The line number (0-indexed) is used as the vector's ID.
pub fn load_vectors_from_csv<P: AsRef<Path>>(
    path: P,
) -> Result<Vec<VectorRecord>, Box<dyn Error>> {
    let file = File::open(path)?;
    let reader = io::BufReader::new(file);

    let mut vectors = Vec::new();
    for (id, line_result) in reader.lines().enumerate() {
        let line = line_result?;
        if line.trim().is_empty() { // Skip empty lines
            continue;
        }
        match parse_csv_line(&line) {
            Some(vector) => vectors.push(VectorRecord { id, vector }),
            None => eprintln!("Warning: Could not parse line {} as vector: '{}'", id, line),
        }
    }
    Ok(vectors)
}
