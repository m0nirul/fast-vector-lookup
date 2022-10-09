# fast-vector-lookup

A command-line utility designed for rapidly finding similar vectors within a preloaded dataset using various distance metrics. It's ideal for tasks requiring efficient similarity searches, such as semantic search, recommendation systems, or data clustering.

## Features

- Load vectors from a file (CSV format supported initially).
- Implement common distance metrics (e.g., cosine similarity, Euclidean distance).
- Query a given vector and retrieve top-k similar results.
- User-friendly command-line interface.

## Installation

To build and run this project, you'll need the Rust toolchain installed. If you don't have Rust, you can install it via `rustup.rs`.

1.  **Clone the repository:**
    ```bash
    git clone https://github.com/your-username/fast-vector-lookup.git
    cd fast-vector-lookup
    ```

2.  **Build the project:**
    ```bash
    cargo build --release
    ```
    The executable will be located at `target/release/fast-vector-lookup`.

## Usage

The `fast-vector-lookup` utility operates by first loading a vector dataset and then allowing queries against it.

### Example: Loading a dataset and querying

Suppose you have a `vectors.csv` file with each row representing a vector (e.g., `0.1,0.2,0.3,...\n`).

1.  **Create a dummy vector file (`vectors.csv`):
    ```csv
    1.0,2.0,3.0
    1.1,2.1,3.1
    10.0,20.0,30.0
    10.1,20.1,30.1
    ```

2.  **Query for similar vectors:**
    To find the top 2 most similar vectors to `1.0,2.0,3.0` using cosine similarity:

    ```bash
    # Run from the project root after building
    ./target/release/fast-vector-lookup \
        --data-file vectors.csv \
        query \
        --vector "1.0,2.0,3.0" \
        --metric cosine \
        --k 2
    ```

    Expected (or similar) output:
    ```
    Top 2 similar vectors (metric: Cosine):
    - 1. Index 0: [1.0, 2.0, 3.0] (Similarity: 1.0000)
    - 2. Index 1: [1.1, 2.1, 3.1] (Similarity: 0.9999)
    ```

### Command-Line Arguments

```
fast-vector-lookup 0.1.0
A command-line utility for quickly finding similar vectors in a dataset.

USAGE:
    fast-vector-lookup [OPTIONS] <COMMAND>

OPTIONS:
    --data-file <PATH>    Path to the dataset file (e.g., CSV)
    -h, --help            Print help information
    -V, --version         Print version information

COMMANDS:
    query    Query a given vector and retrieve top-k similar results
    help     Print this message or the help of the given subcommand(s)
```

For more details on specific commands, use `fast-vector-lookup <COMMAND> --help`.
