use crate::auth::HmacAuthentication;
use crate::rest_api::schema::VariableTable;
use crate::rest_api::{API_VERSION, Client};
use reqwest::Method;

pub trait Variables: Client + HmacAuthentication {
    #[allow(async_fn_in_trait)]
    async fn get_variables(
        &self,
        document_id: &str,
        workspace_id: &str,
        element_id: &str,
    ) -> Result<Vec<VariableTable>, reqwest::Error> {
        let path = format!(
            "/api/{API_VERSION}/variables/d/{document_id}/w/{workspace_id}/e/{element_id}/variables"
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
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::{Authenticated, Key};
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

    impl Client for MockClient {
        fn http(&self) -> &reqwest::Client {
            &self.http
        }

        fn base_url(&self) -> &Url {
            &self.base_url
        }
    }

    impl HmacAuthentication for MockClient {}

    impl Authenticated for MockClient {
        fn get_access_key(&self) -> &Key {
            &self.access_key
        }

        fn get_secret_key(&self) -> &Key {
            &self.secret_key
        }
    }

    #[tokio::test]
    async fn test_get_variables() {
        // Given
        let document_id = "did";
        let workspace_id = "wid";
        let element_id = "eid";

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
                "/api/v14/variables/d/{document_id}/w/{workspace_id}/e/{element_id}/variables"
            )))
            .and(query_param("includeValuesAndReferencedVariables", "true"))
            .respond_with(ResponseTemplate::new(200).set_body_json(response_body))
            .mount(&mock_server)
            .await;
        let client = MockClient::new(mock_server.uri());

        // When
        let result = client
            .get_variables(document_id, workspace_id, element_id)
            .await
            .expect("Failed to get variables");

        // Then
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].variables[0].name, "width");
    }
}
