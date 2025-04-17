#![deny(clippy::all)]

use clap::Parser;
use fast_vector_lookup::{data, distance};

// Basic CLI setup assuming clap is used
#[derive(Parser, Debug)]
#[command(author, version, about = "A command-line utility for finding similar vectors.")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(clap::Subcommand, Debug)]
enum Commands {
    /// Load a dataset from a specified file path
    Load {
        #[arg(short, long)]
        path: String,
        #[arg(short, long, default_value = "csv")]
        format: String,
    },
    /// Query the loaded dataset with a given vector
    Query {
        #[arg(short, long)]
        vector: String, // e.g., "1.0,2.0,3.0"
        #[arg(short, long, default_value_t = 5)]
        k: usize,
        #[arg(short, long, default_value = "cosine")]
        metric: String,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Load { path, format } => {
            println!("Attempting to load data from '{}' in '{}' format.", path, format);
            // Placeholder: In reality, you'd call data::load_vectors()
            // let vectors = data::load_vectors(&path, &format).expect("Failed to load vectors");
            // let dataset = fast_vector_lookup::VectorDataset::new(vectors).expect("Failed to create dataset");
            println!("(Data loading logic would go here)");
        }
        Commands::Query { vector, k, metric } => {
            println!(
                "Attempting to query vector '{}' for top {} results using {} metric.",
                vector, k, metric
            );
            // Placeholder: In reality, you'd parse vector, select metric, and query dataset
            // let query_vec = parse_vector_string(&vector).expect("Invalid vector format");
            // let results = dataset.query_top_k(&query_vec, k, chosen_metric);
            println!("(Query logic would go here)");
        }
    }
}
