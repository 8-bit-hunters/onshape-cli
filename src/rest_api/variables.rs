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
