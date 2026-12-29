
use std::collections::HashMap;
use serde::{Deserialize, Serialize};



#[derive(Serialize, Deserialize,Clone)]
#[serde(rename_all = "PascalCase")]
pub struct HttpAction {
    pub action_id: String,
    pub action_name: String,
    pub app_id: String,
    pub environment_id: String,
    pub opts: HttpActionOpts,
}


#[derive(Serialize, Deserialize,Clone)]
#[serde(rename_all = "PascalCase")]
pub struct HttpActionOpts {
    pub method: String,
    pub url: String,
    pub headers: HashMap<String, Vec<String>>,
    pub query: HashMap<String, Vec<String>>,
    pub body: Vec<u8>,
    pub cookies: HashMap<String, Vec<String>>,
}





