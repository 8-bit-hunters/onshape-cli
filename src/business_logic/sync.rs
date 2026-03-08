//! Implements the core logic for the `sync` command.
//!
//! This module is responsible for orchestrating the entire synchronization process.
//! It loads necessary configurations, builds and API client, fetches the current state
//! from Onshape, compares it with the local configuration, and applies any
//! necessary changes by calling the Onshape API.
use onshape_api::client::OnshapeClient;
use onshape_api::configuration::{OnshapeAuthentication, OnshapeEnvironment, VariableConfig};
use onshape_api::rest_api::schema::VariableInfo;
use onshape_api::rest_api::variables::Variables;

/// The main entry point for the `sync` command logic.
///
/// This function performs the followings:
///
/// - Loads environment variables from `.env` file if present.
/// - Loads application configuration from `.onshape-cli-config.yaml`.
/// - Builds the [`OnshapeClient`].
/// - Performs synchronization logic.
///
/// # Errors
///
/// This function will return an error if any of the configuration loading steps fail,
/// or if there is an error during the API communication.
pub async fn run_sync() -> Result<(), Box<dyn std::error::Error>> {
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

/// Compares the desired variables with existing variables and adds any that are missing.
///
/// This function fetches the current list of variables from the specified Onshape element.
/// It then iterates through the `variables_to_add` list. If a variable from this list does
/// not already exist in the remote element (matched by name), it is added to the list of
/// variables to be posted back to Onshape.
///
/// ⚠ This function only **adds** new variables. It does not update the expressions of existing
/// variables with the same name, or does it remove any variables.
///
/// # Arguments
///
/// - `client` - An API client that implements the [`Variables`] trait.
/// - `environment` - The target Onshape document context.
/// - `variables_to_add` - A vector of [`VariableInfo`] structs of representing the desired state.
async fn sync_variables(
    client: &impl Variables,
    environment: &OnshapeEnvironment,
    variables_to_add: Vec<VariableInfo>,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut existing = fetch_variables_from(client, environment).await?;

    let mut changed = false;

    for var in variables_to_add {
        if !existing.iter().any(|v| v.name == var.name) {
            println!("Add variable: {:?}", var);
            existing.push(var);
            changed = true;
        }
    }

    if changed {
        client.set_variables(environment, existing).await?;
    } else {
        println!("Nothing to add");
    }

    Ok(())
}

/// Fetches the list of variables from the first variable table in an Onshape element.
///
/// # Returns
///
/// The variables from the **first** [`VariableTable`](onshape_api::rest_api::schema::VariableTable)
/// from the response. If the response is empty or contains no variable tables,
/// it returns an empty vector.
///
/// # Arguments
///
/// - `client` - An API client that implements the [`Variables`] trait.
/// - `environment` - The target Onshape document context.
async fn fetch_variables_from(
    client: &impl Variables,
    environment: &OnshapeEnvironment,
) -> Result<Vec<VariableInfo>, Box<dyn std::error::Error>> {
    Ok(client
        .get_variables(environment)
        .await?
        .first()
        .map(|table| table.variables.clone())
        .unwrap_or_default())
}

#[cfg(test)]
mod tests {
    mod fetch_variables {
        use crate::business_logic::sync::fetch_variables_from;
        use crate::business_logic::test_util::{MockClient, dummy_env};
        use onshape_api::rest_api::schema::{VariableInfo, VariableTable, VariableType};

        #[tokio::test]
        async fn when_document_does_not_have_variables() {
            // Given
            let client = MockClient::default().get_variables_result(vec![]);
            let env = dummy_env();

            // When
            let result = fetch_variables_from(&client, &env).await.expect("Failed");

            // Then
            assert!(result.is_empty());
            assert_eq!(
                client
                    .captured_environment
                    .lock()
                    .expect("Failed to lock mutex")
                    .clone()
                    .expect("Environment was not set"),
                env
            )
        }

        #[tokio::test]
        async fn when_document_has_multiple_variable_table() {
            // Given
            let variables = vec![
                VariableInfo {
                    name: "test1".to_string(),
                    variable_type: VariableType::Length,
                    expression: "1 mm".to_string(),
                    description: "first variable table".to_string(),
                    value: None,
                },
                VariableInfo {
                    name: "test2".to_string(),
                    variable_type: VariableType::Length,
                    expression: "2 mm".to_string(),
                    description: "second variable table".to_string(),
                    value: None,
                },
            ];
            let variable_tables = vec![
                VariableTable {
                    variables: variables.clone(),
                },
                VariableTable { variables: vec![] },
            ];
            let client = MockClient::default().get_variables_result(variable_tables);
            let env = dummy_env();

            // When
            let result = fetch_variables_from(&client, &env).await.expect("Failed");

            // Then
            assert!(!result.is_empty());
            assert_eq!(result, variables);
            assert_eq!(
                client
                    .captured_environment
                    .lock()
                    .expect("Failed to lock mutex")
                    .clone()
                    .expect("Environment was not set"),
                env
            )
        }
    }

    mod sync_variables {
        use crate::business_logic::sync::sync_variables;
        use crate::business_logic::test_util::{MockClient, dummy_env};
        use onshape_api::rest_api::schema::{VariableInfo, VariableTable, VariableType};

        #[tokio::test]
        async fn test_when_the_variables_are_already_synced() {
            // Given
            let variables = vec![
                VariableInfo {
                    name: "test1".to_string(),
                    variable_type: VariableType::Length,
                    expression: "1 mm".to_string(),
                    description: "first variable table".to_string(),
                    value: None,
                },
                VariableInfo {
                    name: "test2".to_string(),
                    variable_type: VariableType::Length,
                    expression: "2 mm".to_string(),
                    description: "second variable table".to_string(),
                    value: None,
                },
            ];

            let client = MockClient::default().get_variables_result(vec![VariableTable {
                variables: variables.clone(),
            }]);
            let env = dummy_env();

            // When
            let result = sync_variables(&client, &env, variables).await;

            // Then
            assert!(result.is_ok());
            assert!(
                client
                    .captured_variables
                    .lock()
                    .expect("Failed to lock mutex")
                    .clone()
                    .is_none()
            );
        }

        #[tokio::test]
        async fn test_when_the_variables_are_unsynced() {
            // Given
            let variables = vec![
                VariableInfo {
                    name: "test1".to_string(),
                    variable_type: VariableType::Length,
                    expression: "1 mm".to_string(),
                    description: "first variable table".to_string(),
                    value: None,
                },
                VariableInfo {
                    name: "test2".to_string(),
                    variable_type: VariableType::Length,
                    expression: "2 mm".to_string(),
                    description: "second variable table".to_string(),
                    value: None,
                },
            ];

            let client = MockClient::default().get_variables_result(vec![VariableTable {
                variables: vec![VariableInfo {
                    name: "test1".to_string(),
                    variable_type: VariableType::Length,
                    expression: "1 mm".to_string(),
                    description: "first variable table".to_string(),
                    value: None,
                }],
            }]);
            let env = dummy_env();

            // When
            let result = sync_variables(&client, &env, variables.clone()).await;

            // Then
            assert!(result.is_ok());
            assert_eq!(
                client
                    .captured_variables
                    .lock()
                    .expect("Failed to lock mutex")
                    .clone()
                    .expect("Variables were not set"),
                variables
            );
        }
    }
}
