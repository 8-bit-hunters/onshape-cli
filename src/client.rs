use crate::auth::{Authenticated, HmacAuthentication, Key};
use crate::schema::WorkspaceInfo;
use reqwest::{Client, Method};
use std::fmt::{Display, Formatter};
use url::Url;

#[derive(Debug)]
pub struct OnshapeClient {
    access_key: Key,
    secret_key: Key,
    base_url: Url,
    http: Client,
}

impl OnshapeClient {
    pub fn builder() -> OnshapeClientBuilder {
        OnshapeClientBuilder::default()
    }

    pub async fn get_document_workspaces(
        &self,
        did: &str,
    ) -> Result<Vec<WorkspaceInfo>, reqwest::Error> {
        let path = format!("/api/documents/d/{did}/workspaces");
        let url = self.base_url.join(&path).unwrap();

        let headers = self.signed_headers(Method::GET, &url).unwrap();

        let response = self
            .http
            .get(url)
            .headers(headers)
            .send()
            .await?
            .error_for_status()?;

        response.json::<Vec<WorkspaceInfo>>().await
    }
}

impl Authenticated for OnshapeClient {
    fn get_access_key(&self) -> &Key {
        &self.access_key
    }

    fn get_secret_key(&self) -> &Key {
        &self.secret_key
    }
}

impl HmacAuthentication for OnshapeClient {}

pub struct OnshapeClientBuilder {
    access_key: Option<Key>,
    secret_key: Option<Key>,
    base_url: Option<Url>,
}

impl OnshapeClientBuilder {
    pub fn access_key(mut self, key: Key) -> Self {
        self.access_key = Some(key);
        self
    }

    pub fn secret_key(mut self, key: Key) -> Self {
        self.secret_key = Some(key);
        self
    }

    pub fn base_url(mut self, url: &str) -> Result<Self, url::ParseError> {
        self.base_url = Some(Url::parse(url)?);
        Ok(self)
    }

    pub fn build(self) -> Result<OnshapeClient, BuildError> {
        let client = OnshapeClient {
            access_key: self.access_key.ok_or(BuildError::MissingAccessKey)?,
            secret_key: self.secret_key.ok_or(BuildError::MissingSecretKey)?,
            base_url: self.base_url.ok_or(BuildError::MissingUrl)?,
            http: Client::new(),
        };
        Ok(client)
    }
}

impl Default for OnshapeClientBuilder {
    fn default() -> Self {
        let default_url = Url::parse("https://cad.onshape.com").ok();
        Self {
            access_key: None,
            secret_key: None,
            base_url: default_url,
        }
    }
}

#[derive(Debug, PartialEq)]
#[allow(clippy::enum_variant_names)]
pub enum BuildError {
    MissingAccessKey,
    MissingSecretKey,
    MissingUrl,
}

impl Display for BuildError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let message = match self {
            BuildError::MissingAccessKey => "missing access key",
            BuildError::MissingSecretKey => "missing secret key",
            BuildError::MissingUrl => "missing base url",
        };
        write!(f, "{message}")
    }
}

impl std::error::Error for BuildError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn when_all_fields_are_set() {
        // Given
        let access_key = Key::new("access".to_string().into_bytes());
        let secret_key = Key::new("secret".to_string().into_bytes());
        let url = "https://www.google.com/";
        let builder = OnshapeClientBuilder::default()
            .access_key(access_key.clone())
            .secret_key(secret_key.clone())
            .base_url(url)
            .expect("Failed to create builder");

        // When
        let result = builder.build().expect("Failed to build client");

        // Then
        assert_eq!(result.access_key, access_key);
        assert_eq!(result.secret_key, secret_key);
        assert_eq!(result.base_url.as_str(), url);
    }

    #[test]
    fn when_missing_access_key() {
        // Given
        let builder = OnshapeClientBuilder::default()
            .secret_key(Key::new("secret".to_string().into_bytes()))
            .base_url("https://cad.onshape.com")
            .expect("Failed to create builder");

        // When
        let result = builder.build();

        // Then
        assert_eq!(result.unwrap_err(), BuildError::MissingAccessKey);
    }

    #[test]
    fn when_missing_secret_key() {
        // Given
        let builder = OnshapeClientBuilder::default()
            .access_key(Key::new("access".to_string().into_bytes()))
            .base_url("https://cad.onshape.com")
            .expect("Failed to create builder");

        // When
        let result = builder.build();

        // Then
        assert_eq!(result.unwrap_err(), BuildError::MissingSecretKey)
    }

    #[test]
    fn when_missing_base_url() {
        // Given
        let builder = OnshapeClientBuilder::default()
            .access_key(Key::new("access".to_string().into_bytes()))
            .secret_key(Key::new("secret".to_string().into_bytes()));

        // When
        let result = builder.build().expect("Failed to build client");

        // Then
        assert_eq!(result.base_url.as_str(), "https://cad.onshape.com/")
    }

    #[test]
    fn when_invalid_url_is_provided() {
        // Given
        let builder = OnshapeClientBuilder::default()
            .access_key(Key::new("access".to_string().into_bytes()))
            .secret_key(Key::new("secret".to_string().into_bytes()));

        // When
        let result = builder.base_url("not a valid url");

        // Then
        assert!(result.is_err());
    }
}
