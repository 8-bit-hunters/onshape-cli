use clap::{Parser, Subcommand};
use onshape_api::business_logic::sync_variables;
use onshape_api::client::OnshapeClient;
use onshape_api::configuration::{OnshapeAuthentication, OnshapeEnvironment, VariableConfig};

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

async fn run_sync() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    let config = OnshapeAuthentication::from_env()?;
    println!("Onshape authentication loaded successfully.");

    let environment = OnshapeEnvironment::load_config()?;
    println!("loaded Onshape environment:\n{:#?}", environment);

    let client = OnshapeClient::builder()
        .access_key(config.access_key)
        .secret_key(config.secret_key)
        .base_url("https://cad.onshape.com")?
        .build()?;

    let variables_to_add = VariableConfig::load_variables()?;
    println!("loaded variable config:\n{:#?}", variables_to_add);

    sync_variables(&client, &environment, variables_to_add).await?;

    Ok(())
}
