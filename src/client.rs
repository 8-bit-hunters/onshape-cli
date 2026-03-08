//! Provides the primary client for interacting with the Onshape API.
//!
//! This module contains the [`OnshapeClient`], which is the main entry point for
//! making API calls. It holds authentication details and an HTTP client.
//! The client is configured and created using the [`OnshapeClientBuilder`].
//!
//! # Example
//!
//! ```
//! use onshape_api::client::OnshapeClient;
//! use onshape_api::auth::Key;
//!
//! let access_key = Key::from("YOUR_ACCESS_KEY");
//! let secret_key = Key::from("YOUR_SECRET_KEY");
//!
//! let client = OnshapeClient::builder()
//!     .access_key(access_key)
//!     .secret_key(secret_key)
//!     .build()
//!     .expect("Failed to build client");
//!
//! // Now you can use the client to make API calls.
//! ```
use crate::auth::{Authenticated, HmacAuthentication, Key};
use crate::rest_api;
use crate::rest_api::variables::Variables;
use reqwest::Client;
use std::fmt::{Display, Formatter};
use url::Url;

/// The main client for making authenticated requests to the Onshape API.
///
/// An `OnshapeClient` is created using [`OnshapeClient::builder()`]. It
/// encapsulates the authentication keys, the base API URL, and persistent
/// `request::Client`.
///
/// The client implements various traits (e.g., [`Variables`]) which provide
/// the actual API endpoint methods.
#[derive(Debug)]
pub struct OnshapeClient {
    access_key: Key,
    secret_key: Key,
    base_url: Url,
    http: Client,
}

impl OnshapeClient {
    /// Returns a new [`OnshapeClientBuilder`] to construct a client.
    ///
    /// This is the standard entry point for creating an `OnshapeClient`.
    pub fn builder() -> OnshapeClientBuilder {
        OnshapeClientBuilder::default()
    }
}

/// Provides the authentication keys required for signing requests.
impl Authenticated for OnshapeClient {
    fn access_key(&self) -> &Key {
        &self.access_key
    }

    fn secret_key(&self) -> &Key {
        &self.secret_key
    }
}

/// A marker trait indicating the client uses HMAC-based request signing.
impl HmacAuthentication for OnshapeClient {}

/// Provides the underlying `request` HTTP client and base URL to REST API implementation.
impl rest_api::HttpClient for OnshapeClient {
    fn http(&self) -> &Client {
        &self.http
    }

    fn base_url(&self) -> &Url {
        &self.base_url
    }
}

/// Provides the concrete implementation for the `Variables` API endpoint group.
impl Variables for OnshapeClient {}

/// A builder for creating an [`OnshapeClient].
///
/// It is constructed using [`OnshapeClient::builder()`].
///
/// ⚠ All fields must be set before calling [`build()`](OnshapeClientBuilder::build).
pub struct OnshapeClientBuilder {
    access_key: Option<Key>,
    secret_key: Option<Key>,
    base_url: Option<Url>,
}

impl OnshapeClientBuilder {
    /// Sets the API access key.
    pub fn access_key(mut self, key: Key) -> Self {
        self.access_key = Some(key);
        self
    }

    /// Sets the API secret key.
    pub fn secret_key(mut self, key: Key) -> Self {
        self.secret_key = Some(key);
        self
    }

    /// Sets the base URL for the Onshape API.
    ///
    /// If not set, it defaults to `https://cad.onshape.com`.
    ///
    /// # Errors
    ///
    /// Returns an error if the provided string is not a valid URL.
    pub fn base_url(mut self, url: &str) -> Result<Self, url::ParseError> {
        self.base_url = Some(Url::parse(url)?);
        Ok(self)
    }

    /// Consumes the builder and returns a configured [`OnshapeClient`].
    ///
    /// # Errors
    ///
    /// Returns a [`BuildError`] if any of the required fields
    /// have not been set.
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

/// Provides a default builder with the base URL set to `https://cad.onshape.com`.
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

/// An error that can occur when building an [`OnshapeClient`].
#[derive(Debug, PartialEq)]
#[allow(clippy::enum_variant_names)]
pub enum BuildError {
    /// The access key was not provided.
    MissingAccessKey,
    /// The secret key was not provided.
    MissingSecretKey,
    /// The base URL was not provided or was invalid.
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
        let access_key = Key::from("access");
        let secret_key = Key::from("secret");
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
            .secret_key(Key::from("secret"))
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
            .access_key(Key::from("access"))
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
            .access_key(Key::from("access"))
            .secret_key(Key::from("secret"));

        // When
        let result = builder.build().expect("Failed to build client");

        // Then
        assert_eq!(result.base_url.as_str(), "https://cad.onshape.com/")
    }

    #[test]
    fn when_invalid_url_is_provided() {
        // Given
        let builder = OnshapeClientBuilder::default()
            .access_key(Key::from("access"))
            .secret_key(Key::from("secret"));

        // When
        let result = builder.base_url("not a valid url");

        // Then
        assert!(result.is_err());
    }
}
