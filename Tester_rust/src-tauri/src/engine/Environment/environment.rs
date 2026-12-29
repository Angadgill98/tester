
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Environment {
    pub environment_id: String,
    pub environment_name: String,
    pub app_id: String,
    pub keys_values: HashMap<String, serde_json::Value>,
}
