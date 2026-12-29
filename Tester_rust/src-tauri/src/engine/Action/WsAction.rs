

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Serialize, Deserialize,Clone)]
#[serde(rename_all = "PascalCase")]
pub struct WSOpts {
    pub url: String,
    pub headers: HashMap<String, String>,
    pub query_params: HashMap<String, String>,
    pub subprotocols: Vec<String>,
    pub handshake_timeout: i64,
    pub write_timeout: i64,
}

#[derive(Serialize, Deserialize,Clone)]
#[serde(rename_all = "PascalCase")]
pub struct WSMessage {
    pub message_id: String,
    pub sequence: i32,
    pub message_type: String,
    pub payload: Vec<u8>,
}

#[derive(Serialize, Deserialize,Clone)]
#[serde(rename_all = "PascalCase")]
pub struct WSAction {
    pub action_id: String,
    pub app_id: String, 
    pub action_name: String,
    pub environment_id: String,
    pub messages: Vec<WSMessage>,
    pub opts: WSOpts,
}




