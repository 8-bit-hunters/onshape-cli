use crate::business_logic::sync::run_sync;
use clap::{Parser, Subcommand};

pub mod business_logic;

/// Simple CLI application to interact with Onshape.
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug, Clone, PartialEq)]
enum Commands {
    /// Sync project environment with Onshape.
    Sync,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    match args.command {
        Commands::Sync => run_sync().await?,
    }

    Ok(())
}
