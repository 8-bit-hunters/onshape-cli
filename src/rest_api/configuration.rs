use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct OnshapeEnvironment {
    pub document_id: String,
    pub workspace_id: String,
    pub element_id: String,
}
