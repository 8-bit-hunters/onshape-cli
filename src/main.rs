use clap::{Parser, Subcommand};
use onshape_api::business_logic::fetch_variables_from;
use onshape_api::client::OnshapeClient;
use onshape_api::configuration::{OnshapeAuthentication, OnshapeEnvironment, VariableConfig};
use onshape_api::rest_api::variables::Variables;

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

    if args.command == Commands::Sync {
        dotenvy::dotenv().ok();

        let config = OnshapeAuthentication::from_env()?;
        println!("Onshape authentication loaded successfully.");

        let client = OnshapeClient::builder()
            .access_key(config.access_key)
            .secret_key(config.secret_key)
            .base_url("https://cad.onshape.com")?
            .build()?;

        let environment = OnshapeEnvironment::load_config()?;
        println!("loaded Onshape environment:\n{:#?}", environment);

        let variables_to_add = VariableConfig::load_variables()?;
        println!("loaded variable config:\n{:#?}", variables_to_add);

        let mut existing_variables = fetch_variables_from(&client, &environment).await?;

        let mut do_update = false;

        for variable_to_add in variables_to_add {
            let exist = existing_variables
                .iter()
                .any(|v| v.name == variable_to_add.name);
            if !exist {
                println!("Add variable: {:?}", variable_to_add);
                existing_variables.push(variable_to_add);
                do_update = true;
            }
        }

        if do_update {
            client
                .set_variables(&environment, existing_variables)
                .await?;
        } else {
            println!("Nothing to add.")
        }
    }

    Ok(())
}
