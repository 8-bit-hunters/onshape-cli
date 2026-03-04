use onshape_api::client::OnshapeClient;
use onshape_api::configuration::{OnshapeAuthentication, OnshapeEnvironment, VariableConfig};
use onshape_api::rest_api::schema::VariableInfo;
use onshape_api::rest_api::variables::Variables;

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
