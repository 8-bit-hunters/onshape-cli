//! Provides the traits for interacting
//! with the [Variables API](https://cad.onshape.com/glassworks/explorer#/Variables).
//!
//! This module defines the high-level interface for fetching and updating variables
//! within an Onshape document. The functionality is exposed through the [`Variables`]
//! trait.
use crate::auth::HmacAuthentication;
use crate::configuration::OnshapeEnvironment;
use crate::rest_api::schema::{VariableInfo, VariableTable};
use crate::rest_api::{API_VERSION, HttpClient};
use reqwest::Method;

/// A trait that provides methods for interacting with
/// the [Variables API](https://cad.onshape.com/glassworks/explorer#/Variables).
///
/// This trait uses default implementations for its methods, meaning any client
/// that implements the required supertraits can gain this functionality by
/// simply implementing the trait:
/// ```
/// use reqwest::Client;
/// use url::Url;
/// use onshape_api::rest_api::variables::Variables;
/// # use onshape_api::rest_api::HttpClient;
/// # use onshape_api::auth::{Authenticated, HmacAuthentication, Key};
///
/// struct MyClient {}
///
/// impl Variables for MyClient {}
/// # impl HmacAuthentication for MyClient {}
/// # impl Authenticated for MyClient {fn access_key(&self) -> &Key {
/// #        todo!()
/// #    }
/// # fn secret_key(&self) -> &Key {
/// #        todo!()
/// #    }}
/// # impl HttpClient for MyClient {fn http(&self) -> &Client {
/// #        todo!()
/// #    }
/// #
/// # fn base_url(&self) -> &Url {
/// #        todo!()
/// #    }}
/// ```
pub trait Variables: HttpClient + HmacAuthentication {
    /// Fetches the variable tables from a specific Onshape element.
    ///
    /// This method sends the `GET` request to the
    /// `/variables/d/{did}/{wv}/{wvid}/e/{eid}/variables` endpoint.
    /// See [OpenAPI description](https://cad.onshape.com/glassworks/explorer#/Variables/getVariables).
    ///
    /// # Arguments
    ///
    /// - `environment` - A reference to an [`OnshapeEnvironment`] specifying the
    ///   target document, workspace and element.
    ///
    /// # Returns
    ///
    /// A `Result` containing a vector of [`VariableTable`]s on success, or a
    /// [`reqwest::Error`] on failure.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use onshape_api::client::OnshapeClient;
    /// # use onshape_api::configuration::OnshapeEnvironment;
    /// # use onshape_api::rest_api::variables::Variables;
    /// # async fn run(client: &OnshapeClient, env: &OnshapeEnvironment) -> Result<(), Box<dyn std::error::Error>> {
    /// let variable_tables = client.get_variables(env).await?;
    ///
    /// for table in variable_tables {
    ///     for variable in table.variables {
    ///         println!("Found variable: {}", variable.name);
    ///     }
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[allow(async_fn_in_trait)]
    async fn get_variables(
        &self,
        environment: &OnshapeEnvironment,
    ) -> Result<Vec<VariableTable>, reqwest::Error> {
        let path = format!(
            "/api/{API_VERSION}/variables/d/{}/w/{}/e/{}/variables",
            environment.document_id, environment.workspace_id, environment.element_id,
        );
        let mut url = self
            .base_url()
            .join(&path)
            .expect("Failed to create URL endpoint");

        url.query_pairs_mut()
            .append_pair("includeValuesAndReferencedVariables", "true");

        let headers = self
            .signed_headers(Method::GET, &url)
            .expect("Failed to create headers");

        let response = self
            .http()
            .get(url)
            .headers(headers)
            .send()
            .await?
            .error_for_status()?;

        response.json::<Vec<VariableTable>>().await
    }

    /// Updates variables in a specific Onshape element.
    ///
    /// This method sends a `POST` request to the
    /// `/variables/d/{did}/w/{wid}/e/{eid}/variables` endpoint with the provided
    /// variables as a JSON payload.
    /// See [OpenAPI description](https://cad.onshape.com/glassworks/explorer#/Variables/setVariables).
    ///
    /// # Arguments
    ///
    /// - `environment` - A reference to an [`OnshapeEnvironment`] specifying the target
    ///   document, workspace, and element.
    /// - `variables` - A vector of [`VariableInfo`] structs representing the variables
    ///   to be updated.
    ///
    /// # Returns
    ///
    /// An empty `Result` on success, or a [`reqwest::Error`] on failure.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use onshape_api::client::OnshapeClient;
    /// # use onshape_api::configuration::OnshapeEnvironment;
    /// # use onshape_api::rest_api::variables::Variables;
    /// # use onshape_api::rest_api::schema::{VariableInfo, VariableType};
    /// # async fn run(client: &OnshapeClient, env: &OnshapeEnvironment) -> Result<(), Box<dyn std::error::Error>> {
    /// let vars_to_update = vec![
    ///     VariableInfo {
    ///         name: "length".to_string(),
    ///         expression: "150 mm".to_string(),
    ///         variable_type: VariableType::Length,
    ///         description: String::new(),
    ///         value: None,
    ///     }
    /// ];
    ///
    /// client.set_variables(env, vars_to_update).await?;
    /// println!("Variables updated successfully!");
    /// # Ok(())
    /// # }
    /// ```
    #[allow(async_fn_in_trait)]
    async fn set_variables(
        &self,
        environment: &OnshapeEnvironment,
        variables: Vec<VariableInfo>,
    ) -> Result<(), reqwest::Error> {
        let path = format!(
            "/api/{API_VERSION}/variables/d/{}/w/{}/e/{}/variables",
            environment.document_id, environment.workspace_id, environment.element_id,
        );
        let url = self
            .base_url()
            .join(&path)
            .expect("Failed to create URL endpoint");

        let headers = self
            .signed_headers(Method::POST, &url)
            .expect("Failed to create headers");

        self.http()
            .post(url)
            .headers(headers)
            .json(&variables)
            .send()
            .await?
            .error_for_status()?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::{Authenticated, Key};
    use crate::rest_api::schema::{VariableInfo, VariableType};
    use serde_json::json;
    use url::Url;
    use wiremock::matchers::{method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    struct MockClient {
        base_url: Url,
        http: reqwest::Client,
        access_key: Key,
        secret_key: Key,
    }

    impl MockClient {
        fn new(uri: String) -> Self {
            Self {
                base_url: Url::parse(uri.as_str()).expect("Failed to parse url"),
                http: reqwest::Client::new(),
                access_key: Key::from("ak"),
                secret_key: Key::from("sk"),
            }
        }
    }

    impl Variables for MockClient {}

    impl HttpClient for MockClient {
        fn http(&self) -> &reqwest::Client {
            &self.http
        }

        fn base_url(&self) -> &Url {
            &self.base_url
        }
    }

    impl HmacAuthentication for MockClient {}

    impl Authenticated for MockClient {
        fn access_key(&self) -> &Key {
            &self.access_key
        }

        fn secret_key(&self) -> &Key {
            &self.secret_key
        }
    }

    #[tokio::test]
    async fn test_get_variables() {
        // Given
        let environment = OnshapeEnvironment {
            document_id: "did".to_string(),
            workspace_id: "wid".to_string(),
            element_id: "eid".to_string(),
        };

        let response_body = json!([{
            "variablesStudioReference": null,
            "variables": [
                {
                    "type": "LENGTH",
                    "name": "width",
                    "value": null,
                    "expression": "45 mm",
                    "description": "auto-generated"
                }
            ]
        }]);

        let mock_server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path(format!(
                "/api/v14/variables/d/{}/w/{}/e/{}/variables",
                environment.document_id, environment.workspace_id, environment.element_id,
            )))
            .and(query_param("includeValuesAndReferencedVariables", "true"))
            .respond_with(ResponseTemplate::new(200).set_body_json(response_body))
            .mount(&mock_server)
            .await;
        let client = MockClient::new(mock_server.uri());

        // When
        let result = client
            .get_variables(&environment)
            .await
            .expect("Failed to get variables");

        // Then
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].variables[0].name, "width");
        assert_eq!(result[0].variables[0].value, None);
        assert_eq!(result[0].variables[0].variable_type, VariableType::Length);
        assert_eq!(result[0].variables[0].expression, "45 mm");
        assert_eq!(result[0].variables[0].description, "auto-generated");
    }

    #[tokio::test]
    async fn test_set_variables() {
        // Given
        let environment = OnshapeEnvironment {
            document_id: "did".to_string(),
            workspace_id: "wid".to_string(),
            element_id: "eid".to_string(),
        };

        let expected_body = json!([
            {
                "name": "length",
                "type": "LENGTH",
                "description": "box length",
                "expression": "30 mm"
            },
            {
                "name": "width",
                "type": "LENGTH",
                "description": "box width",
                "expression": "25 mm"
            }
        ]);

        let mock_server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(format!(
                "/api/v14/variables/d/{}/w/{}/e/{}/variables",
                environment.document_id, environment.workspace_id, environment.element_id,
            )))
            .and(wiremock::matchers::body_json(expected_body))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({})))
            .expect(1)
            .mount(&mock_server)
            .await;

        let client = MockClient::new(mock_server.uri());

        let vars = vec![
            VariableInfo {
                name: "length".to_string(),
                variable_type: VariableType::Length,
                expression: "30 mm".to_string(),
                description: "box length".to_string(),
                value: None,
            },
            VariableInfo {
                name: "width".to_string(),
                variable_type: VariableType::Length,
                expression: "25 mm".to_string(),
                description: "box width".to_string(),
                value: None,
            },
        ];

        // When
        let result = client.set_variables(&environment, vars).await;

        // Then
        let requests = mock_server.received_requests().await.unwrap();
        assert!(
            result.is_ok(),
            "Test Failed\nWiremock received requests: {:#?}",
            requests
        );
    }
}
