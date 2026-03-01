use serde::Deserialize;

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
pub struct WorkspaceInfo {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Deserialize)]
pub struct VariableTable {
    /// Variables in the variable table
    #[serde(rename = "variables")]
    pub variables: Vec<VariableInfo>,
}

/// Variable in a variable table
#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct VariableInfo {
    /// Variable description
    pub description: String,
    /// Variable expression
    pub expression: String,
    /// Variable name
    pub name: String,
    /// Variable type name, from FeatureScript VariableType
    #[serde(rename = "type")]
    pub variable_type: VariableType,
    /// Variable formatted value
    pub value: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum VariableType {
    Length,
    Angle,
    Number,
    Any,
    Unknown,
}
