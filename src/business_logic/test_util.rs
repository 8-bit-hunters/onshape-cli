use onshape_api::auth::{Authenticated, HmacAuthentication, Key};
use onshape_api::configuration::OnshapeEnvironment;
use onshape_api::rest_api::HttpClient;
use onshape_api::rest_api::schema::{VariableInfo, VariableTable};
use onshape_api::rest_api::variables::Variables;
use reqwest::Error;
use std::sync::Mutex;
use url::Url;

#[allow(dead_code)]
#[derive(Debug, Default)]
pub struct MockClient {
    pub result: Vec<VariableTable>,
    pub captured_environment: Mutex<Option<OnshapeEnvironment>>,
    pub captured_variables: Mutex<Option<Vec<VariableInfo>>>,
}

impl MockClient {
    #[allow(dead_code)]
    pub fn get_variables_result(mut self, value: Vec<VariableTable>) -> Self {
        self.result = value;
        self
    }
}

impl Variables for MockClient {
    async fn get_variables(
        &self,
        environment: &OnshapeEnvironment,
    ) -> Result<Vec<VariableTable>, reqwest::Error> {
        *self.captured_environment.lock().unwrap() = Some(environment.clone());
        Ok(self.result.clone())
    }

    async fn set_variables(
        &self,
        environment: &OnshapeEnvironment,
        variables: Vec<VariableInfo>,
    ) -> Result<(), Error> {
        *self.captured_environment.lock().unwrap() = Some(environment.clone());
        *self.captured_variables.lock().unwrap() = Some(variables);
        Ok(())
    }
}

impl HmacAuthentication for MockClient {}

impl Authenticated for MockClient {
    fn get_access_key(&self) -> &Key {
        todo!()
    }

    fn get_secret_key(&self) -> &Key {
        todo!()
    }
}

impl HttpClient for MockClient {
    fn http(&self) -> &reqwest::Client {
        todo!()
    }

    fn base_url(&self) -> &Url {
        todo!()
    }
}

#[allow(dead_code)]
pub fn dummy_env() -> OnshapeEnvironment {
    OnshapeEnvironment {
        document_id: "did".to_string(),
        workspace_id: "wid".to_string(),
        element_id: "eid".to_string(),
    }
}
