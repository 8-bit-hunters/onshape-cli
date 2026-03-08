use crate::business_logic::sync::run_sync;
use clap::{Parser, Subcommand};

pub mod business_logic;

/// A Simple CLI application to interact with Onshape.
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// The command to execute.
    #[command(subcommand)]
    command: Commands,
}

/// Defines the available subcommands for the CLI.
#[derive(Subcommand, Debug, Clone, PartialEq)]
enum Commands {
    /// Sync the local configuration with the Onshape document.
    ///
    /// This command reads the `.onshape-cli-config.yaml` file and updates the variables
    /// in the configured Onshape document, workspace, and element to match.
    Sync,
}

/// The asynchronous main function for the application.
///
/// It parses command-line arguments and executes the requested command.
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    match args.command {
        Commands::Sync => run_sync().await?,
    }

    Ok(())
}
