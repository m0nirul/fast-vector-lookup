# Fast Vector Lookup

A command-line utility for quickly finding similar vectors in a dataset using various distance metrics.

## Features

- Load vectors from a file (e.g., CSV)
- Implement common distance metrics (e.g., Cosine Similarity, Euclidean Distance)
- Query a given vector and retrieve top-k similar results
- Command-line interface for ease of use

## Build and Run

To build the project, navigate to the project root and run:

```bash
cargo build --release
```

The executable will be located at `target/release/fast-vector-lookup`.

## Usage

The `fast-vector-lookup` utility takes a dataset of vectors, a query vector, and parameters for distance metric and the number of top results to return.

### Command-line Arguments

```
fast-vector-lookup [OPTIONS]

OPTIONS:
    -f, --file <FILE>        Path to the dataset file (e.g., CSV). Each line should be a comma-separated vector.
    -q, --query <VECTOR>     Comma-separated query vector (e.g., "1.0,2.5,3.0").
    -m, --metric <METRIC>    Distance metric to use (e.g., 'cosine', 'euclidean'). Default: 'cosine'.
    -k, --top-k <K>          Number of top similar vectors to return. Default: 5.
    -h, --help               Print help information
    -V, --version            Print version information
```

### Examples

1. **Querying with Cosine Similarity (default) and returning top 3 results:**

   Assume `vectors.csv` contains:
   ```csv
   1.0,2.0,3.0
   1.1,2.1,3.1
   10.0,20.0,30.0
   ```

   ```bash
   target/release/fast-vector-lookup -f vectors.csv -q "1.0,2.0,3.0" -k 3
   ```

   Expected output might look like:
   ```
   Top 3 similar vectors:
   - Index 0: [1.0, 2.0, 3.0] (Similarity: 1.0000)
   - Index 1: [1.1, 2.1, 3.1] (Similarity: 0.9999)
   - Index 2: [10.0, 20.0, 30.0] (Similarity: 1.0000)
   ```

2. **Querying with Euclidean Distance:**

   ```bash
   target/release/fast-vector-lookup -f vectors.csv -q "5.0,5.0,5.0" -m euclidean -k 2
   ```

   Expected output (showing distance instead of similarity for Euclidean):
   ```
   Top 2 similar vectors:
   - Index 1: [1.1, 2.1, 3.1] (Distance: 6.00)
   - Index 0: [1.0, 2.0, 3.0] (Distance: 6.00)
   ```

## Supported Metrics

- `cosine`: Cosine Similarity
- `euclidean`: Euclidean Distance

## Data Formats

Currently, the utility supports loading vectors from CSV files where each line represents a vector with comma-separated floating-point values.