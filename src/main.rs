//! Command-line interface for the fast-vector-lookup utility.

use clap::{Parser, Subcommand};
use anyhow::{Result, Context};
use std::path::PathBuf;

use fast_vector_lookup::{
    VectorStore,
    distance::Metric,
};

/// A command-line utility for quickly finding similar vectors in a dataset.
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
#[command(propagate_version = true)]
struct Args {
    /// Path to the dataset file (e.g., CSV).
    #[arg(long, value_name = "PATH")]
    data_file: PathBuf,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Query a given vector and retrieve top-k similar results.
    Query {
        /// The query vector, as a comma-separated string of floats (e.g., "1.0,2.0,3.0").
        #[arg(long, value_parser = fast_vector_lookup::VectorStore::parse_vector_string)]
        vector: Vec<f32>,

        /// The distance or similarity metric to use (e.g., "cosine", "euclidean").
        #[arg(long, value_parser = clap::value_parser!(Metric))]
        metric: Metric,

        /// The number of top similar results to retrieve.
        #[arg(long, default_value = "5")]
        k: usize,
    },
}

fn main() -> Result<()> {
    let args = Args::parse();

    eprintln!("Loading vectors from '{}'...", args.data_file.display());
    let vector_store = VectorStore::load_from_csv(&args.data_file)
        .context(format!("Failed to load vectors from {}", args.data_file.display()))?;
    eprintln!("Loaded {} vectors, each with dimension {}.", vector_store.vectors.len(), vector_store.dimension);

    match args.command {
        Commands::Query { vector, metric, k } => {
            eprintln!("Querying with vector: {:?}, metric: {:?}, k: {}", vector, metric, k);
            let results = vector_store.query(&vector, metric, k)?;

            println!("Top {} similar vectors (metric: {:?}):", k, metric);
            for (i, (vec_data, score)) in results.iter().enumerate() {
                println!(
                    "- {}. Index {}: {:?} ({}: {:.4})",
                    i + 1,
                    vec_data.id,
                    vec_data.data,
                    match metric {
                        Metric::Cosine => "Similarity",
                        Metric::Euclidean => "Distance",
                    },
                    score
                );
            }
        },
    }

    Ok(())
}
