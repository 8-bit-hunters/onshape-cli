use crate::rest_api::schema::VariableInfo;
use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Debug, Serialize, Deserialize)]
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

#[derive(Debug, Serialize, Deserialize)]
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
