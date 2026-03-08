//! A client library for interacting with the
//! [Onshape API](https://onshape-public.github.io/docs/api-intro/#rest-apis).
//!
//! This crate provides the core functionality for the `onshape-cli` application,
//! offering structured access to Onshape's resources. It includes components for
//! authentication, API client creation, configuration management, and definitions
//! for interacting with the REST API.
//!
//! # Example Usage
//!
//! To use this library, you would typically:
//! 1. Load configuration, potentially from environment variables.
//! 2. Build an `OnshapeClient` isntance.
//! 3. Use the client to interact with Onshape API endpoints.
//!
//! ```no_run
//! use onshape_api::auth::Key;
//! use onshape_api::client::OnshapeClient;
//! use onshape_api::configuration::{OnshapeAuthentication, OnshapeEnvironment};
//! use onshape_api::rest_api::variables::Variables;
//!
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! // 1. Loading configuration
//! let auth = OnshapeAuthentication::from_env()?;
//! let env = OnshapeEnvironment::load_config()?;
//!
//! // 2. Building the Onshape client
//! let client = OnshapeClient::builder()
//!     .access_key(auth.access_key)
//!     .secret_key(auth.secret_key)
//!     .build()?;
//!
//! // 3. Using the client
//! let variable_tables = client.get_variables(&env).await?;
//!
//! println!("{:?}", variable_tables);
//! # Ok(())
//! # }
//! ```
pub mod auth;
pub mod client;
pub mod configuration;
pub mod rest_api;
