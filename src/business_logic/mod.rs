mod test_util;

use crate::configuration::OnshapeEnvironment;
use crate::rest_api::schema::VariableInfo;
use crate::rest_api::variables::Variables;

pub async fn fetch_variables_from(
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
        use crate::business_logic::fetch_variables_from;
        use crate::business_logic::test_util::{MockClient, dummy_env};
        use crate::rest_api::schema::{VariableInfo, VariableTable, VariableType};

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
}
