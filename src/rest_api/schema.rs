//! Defines the data structures (schemas)
//! from the [Onshape REST API](https://cad.onshape.com/glassworks/explorer).
//!
//! This module contains `struct`s and `enum`s that represent the JSON payloads
//! exchanged with the Onshape API. These types are designed to be serialized
//! and deserialized using the [`serde`] framework.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Represents basic information about an Onshape workspace.
///
/// This struct is typically used when the API returns a list or details of workspaces.
#[allow(dead_code)]
#[derive(Debug, Deserialize, Clone, PartialEq)]
pub struct WorkspaceInfo {
    /// The unique identifier of the workspace.
    pub id: String,
    /// The name fo the workspace.
    pub name: String,
}

/// Represents a collection of variables, found within an Onshape variable table.
#[derive(Debug, Deserialize, Clone, PartialEq)]
pub struct VariableTable {
    /// Variables in the variable table
    #[serde(rename = "variables")]
    pub variables: Vec<VariableInfo>,
}

/// Variable in a variable table.
#[derive(Debug, Deserialize, Serialize, Eq, PartialEq, Clone, JsonSchema)]
#[allow(dead_code)]
pub struct VariableInfo {
    /// Variable name.
    pub name: String,
    /// Variable type name, from FeatureScript VariableType.
    #[serde(rename = "type")]
    pub variable_type: VariableType,
    /// Variable expression.
    pub expression: String,
    /// Variable description.
    pub description: String,
    /// Variable formatted value.
    ///
    /// 📝 This field is skipped during serialization (i.e., not sent in requests
    /// but can be present in responses).
    #[serde(skip_serializing)]
    pub value: Option<String>,
}

/// The enumeration of the possible data types for variables in Onshape.
#[derive(Debug, Deserialize, Serialize, Eq, PartialEq, Copy, Clone, JsonSchema)]
#[serde(rename_all = "UPPERCASE")]
pub enum VariableType {
    Length,
    Angle,
    Number,
    Any,
    Unknown,
}
