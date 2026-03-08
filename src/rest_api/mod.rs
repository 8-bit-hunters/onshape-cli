//! Provides the components and traits for interacting
//! with the [Onshape REST API](https://onshape-public.github.io/docs/api-intro/#rest-apis).
//!
//! This module defines common constants and traits that are used across various
//! Onshape API endpoint implementations. It acts as an abstraction layer for
//! HTTP communication and organizes API-specific schemas and logic into submodules.
use url::Url;

pub mod schema;
pub mod variables;

/// The targeted API version for Onshape REST API calls.
///
/// This constant ensures consistency across all API requests made by the client.
pub const API_VERSION: &str = "v14";

/// A trait defining the interface for an HTTP client used by the REST API modules.
///
/// Implementors of this trait provide access to an HTTP client instance and
/// the base URL for API requests.
pub trait HttpClient {
    fn http(&self) -> &reqwest::Client;
    fn base_url(&self) -> &Url;
}
