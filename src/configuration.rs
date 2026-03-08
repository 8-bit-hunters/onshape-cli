//! Manages application configuration for the Onshape CLI.
//!
//! This module defines the data structures and functions required to load configuration
//! from both static files and environment variables. It is the single source of truth for
//! parameters that control the application's connection to Onshape and the operations it performs.
//!
//! # Configuration Sources
//!
//! - **File-based (`.onshape-cli-config.yaml`):** Used for defining the target Onshape
//!   document context (`OnshapeEnvironment`) and specifying the design variables to be
//!   manipulated (`VariableConfig`).
//! - **Environment-based:** Used for securely supplying API credentials (`OnshapeAuthentication`)
//!   without hardcoding them in files.
use crate::auth::Key;
use crate::rest_api::schema::VariableInfo;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use thiserror::Error;

const CONFIG_FILE_NAME: &str = ".onshape-cli-config.yaml";

/// Error type for configuration-related failures.
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("Could not read configuration file: {path:?}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Could not parse configuration file: {path:?}. Invalid format.")]
    Parse {
        path: PathBuf,
        #[source]
        source: serde_yaml::Error,
    },
    #[error("Missing required environment variable: {name}")]
    MissingEnvVar { name: String },
}

/// A single, unified struct representing the entire `.onshape-cli-config.yaml` file.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, JsonSchema)]
pub struct Config {
    #[serde(flatten)]
    pub onshape_environment: OnshapeEnvironment,
    pub variables: Vec<VariableInfo>,
}

/// Represents the Onshape document context, including document,
/// workspace, and element IDs.
///
/// See the [Onshape API Request Documentation](https://onshape-public.github.io/docs/api-intro/#onshape-api-request)
/// for more information about what are them and how to get them.
#[derive(Debug, Serialize, Deserialize, PartialEq, Clone, JsonSchema)]
pub struct OnshapeEnvironment {
    pub document_id: String,
    pub workspace_id: String,
    pub element_id: String,
}

impl OnshapeEnvironment {
    /// Loads the Onshape environment configuration from `.onshape-cli-config.yaml`.
    ///
    /// # Errors
    ///
    /// This function will return an error if:
    /// - `.onshape-cli-config.yaml` cannot be found or read
    /// - The contents of `.onshape-cli-config.yaml` cannot be deserialized into an `OnshapeEnvironment`.
    pub fn load_config() -> Result<OnshapeEnvironment, ConfigError> {
        let config_file = PathBuf::from(CONFIG_FILE_NAME);
        let contents = fs::read_to_string(&config_file).map_err(|e| ConfigError::Io {
            path: config_file.clone(),
            source: e,
        })?;
        let config: OnshapeEnvironment =
            serde_yaml::from_str(&contents).map_err(|e| ConfigError::Parse {
                path: config_file.clone(),
                source: e,
            })?;
        Ok(config)
    }
}

/// Holds the Onshape API authentication keys.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OnshapeAuthentication {
    pub access_key: Key,
    pub secret_key: Key,
}

impl OnshapeAuthentication {
    /// Creates an `OnshapeAuthentication` instance by reading credentials from environment variables.
    ///
    /// It expects `ONSHAPE_ACCESS_KEY` and `ONSHAPE_SECRET_KEY` to be set.
    ///
    /// # Errors
    ///
    /// This function will return an error if either of the environment variables is not set.
    pub fn from_env() -> Result<Self, ConfigError> {
        Ok(Self {
            access_key: Key::new(
                std::env::var("ONSHAPE_ACCESS_KEY")
                    .map_err(|_| ConfigError::MissingEnvVar {
                        name: "ONSHAPE_ACCESS_KEY".to_string(),
                    })?
                    .into_bytes(),
            ),
            secret_key: Key::new(
                std::env::var("ONSHAPE_SECRET_KEY")
                    .map_err(|_| ConfigError::MissingEnvVar {
                        name: "ONSHAPE_SECRET_KEY".to_string(),
                    })?
                    .into_bytes(),
            ),
        })
    }
}

/// Represents the configuration for variables to be updated in the Onshape document.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
pub struct VariableConfig {
    pub variables: Vec<VariableInfo>,
}

impl VariableConfig {
    /// Loads the variables configurations from `.onshape-cli-config.yaml`.
    ///
    /// # Errors
    ///
    /// This function will return an error if:
    /// - `.onshape-cli-config.yaml` cannot be found or read.
    /// - The `variables` field in `.onshape-cli-config.yaml` cannot be deserialized.
    pub fn load_variables() -> Result<Vec<VariableInfo>, ConfigError> {
        let config_file = PathBuf::from(CONFIG_FILE_NAME);
        let contents = fs::read_to_string(&config_file).map_err(|e| ConfigError::Io {
            path: config_file.clone(),
            source: e,
        })?;
        let config: VariableConfig =
            serde_yaml::from_str(&contents).map_err(|e| ConfigError::Parse {
                path: config_file.clone(),
                source: e,
            })?;
        Ok(config.variables)
    }
}
