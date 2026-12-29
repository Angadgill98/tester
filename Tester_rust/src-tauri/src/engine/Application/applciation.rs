
use serde::{Deserialize, Serialize};


#[derive(Serialize, Deserialize,Clone)]
#[serde(rename_all = "PascalCase")]
pub struct Application {
    pub app_id: String,
    pub app_name: String,
    pub parent_app_id: String,
    pub environment_id: Option<String>,
    pub actions: Vec<String>,
    pub sequences: Vec<String>,
    pub children: Vec<String>,
    // pub context:ApplicationExecutionContext
}


// #[derive(Serialize, Deserialize,Clone)]
// pub struct ApplicationExecutionContext{
// }

