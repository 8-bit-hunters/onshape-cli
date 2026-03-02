use crate::auth::Key;
use crate::rest_api::schema::VariableInfo;
use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Debug, Serialize, Deserialize, PartialEq, Clone)]
pub struct OnshapeEnvironment {
    pub document_id: String,
    pub workspace_id: String,
    pub element_id: String,
}

impl OnshapeEnvironment {
    pub fn load_config() -> Result<OnshapeEnvironment, Box<dyn std::error::Error>> {
        let contents = fs::read_to_string("config.yaml")?;
        let config: OnshapeEnvironment = serde_yaml::from_str(&contents)?;
        Ok(config)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OnshapeAuthentication {
    pub access_key: Key,
    pub secret_key: Key,
}

impl OnshapeAuthentication {
    pub fn from_env() -> Result<Self, std::env::VarError> {
        Ok(Self {
            access_key: Key::new(std::env::var("ONSHAPE_ACCESS_KEY")?.into_bytes()),
            secret_key: Key::new(std::env::var("ONSHAPE_SECRET_KEY")?.into_bytes()),
        })
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
pub struct VariableConfig {
    pub variables: Vec<VariableInfo>,
}

impl VariableConfig {
    pub fn load_variables() -> Result<Vec<VariableInfo>, Box<dyn std::error::Error>> {
        let contents = fs::read_to_string("config.yaml")?;
        let config: VariableConfig = serde_yaml::from_str(&contents)?;
        Ok(config.variables)
    }
}
