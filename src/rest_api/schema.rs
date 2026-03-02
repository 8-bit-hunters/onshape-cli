use serde::{Deserialize, Serialize};

#[allow(dead_code)]
#[derive(Debug, Deserialize, Clone, PartialEq)]
pub struct WorkspaceInfo {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Deserialize, Clone, PartialEq)]
pub struct VariableTable {
    /// Variables in the variable table
    #[serde(rename = "variables")]
    pub variables: Vec<VariableInfo>,
}

/// Variable in a variable table
#[derive(Debug, Deserialize, Serialize, Eq, PartialEq, Clone)]
#[allow(dead_code)]
pub struct VariableInfo {
    /// Variable name
    pub name: String,
    /// Variable type name, from FeatureScript VariableType
    #[serde(rename = "type")]
    pub variable_type: VariableType,
    /// Variable expression
    pub expression: String,
    /// Variable description
    pub description: String,
    /// Variable formatted value
    #[serde(skip_serializing)]
    pub value: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Eq, PartialEq, Copy, Clone)]
#[serde(rename_all = "UPPERCASE")]
pub enum VariableType {
    Length,
    Angle,
    Number,
    Any,
    Unknown,
}
