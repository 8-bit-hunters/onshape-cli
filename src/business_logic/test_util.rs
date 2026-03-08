//! Provides test utilities for the `business_logic` module.
//!
//! ❗ This module is intended for internal use within tests only and should
//! not be use in production code.
use onshape_api::auth::{Authenticated, HmacAuthentication, Key};
use onshape_api::configuration::OnshapeEnvironment;
use onshape_api::rest_api::HttpClient;
use onshape_api::rest_api::schema::{VariableInfo, VariableTable};
use onshape_api::rest_api::variables::Variables;
use reqwest::Error;
use std::sync::Mutex;
use url::Url;

/// A mock client for testing business logic that interacts with the
/// [`Variables`] trait.
///
/// This mock allows for setting a predefined result for [`Variables::get_variables`]
/// and captures the arguments passed to [`Variables::get_variables`] and
/// [`Variables::set_variables`] for later assertion. This allows tests to verify
/// both the output of a function and that it called its dependencies with the correct
/// inputs.
#[allow(dead_code)]
#[derive(Debug, Default)]
pub struct MockClient {
    /// The predefined result to be returned by [`Variables::get_variables`].
    pub result: Vec<VariableTable>,
    /// Captures the [`OnshapeEnvironment`] passed to the trait methods for assertion.
    pub captured_environment: Mutex<Option<OnshapeEnvironment>>,
    /// Captures the [`Vec<VariableInfo>`] passed to [`Variables::set_variables`]
    /// for assertion
    pub captured_variables: Mutex<Option<Vec<VariableInfo>>>,
}

impl MockClient {
    /// A builder-style method to set the mock response for [`Variables::get_variables`].
    #[allow(dead_code)]
    pub fn get_variables_result(mut self, value: Vec<VariableTable>) -> Self {
        self.result = value;
        self
    }
}

/// Implements the [`Variables`] trait for testing purposes.
impl Variables for MockClient {
    /// Mock implementation of [`Variables::get_variables`].
    ///
    /// It captures the `environment` argument and returns the predefined
    /// `self.result`.
    async fn get_variables(
        &self,
        environment: &OnshapeEnvironment,
    ) -> Result<Vec<VariableTable>, reqwest::Error> {
        *self.captured_environment.lock().unwrap() = Some(environment.clone());
        Ok(self.result.clone())
    }

    /// Mock implementation of [`Variables::set_variables`].
    ///
    /// It captures the `environment` and `variables` arguments for later inspection
    /// in tests.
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
    fn access_key(&self) -> &Key {
        todo!()
    }

    fn secret_key(&self) -> &Key {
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

/// Creates a dummy [`OnshapeEnvironment`] for use in tests.
///
/// This provides a consistent, boilerplate environment to avoid repetition in tests.
#[allow(dead_code)]
pub fn dummy_env() -> OnshapeEnvironment {
    OnshapeEnvironment {
        document_id: "did".to_string(),
        workspace_id: "wid".to_string(),
        element_id: "eid".to_string(),
    }
}
