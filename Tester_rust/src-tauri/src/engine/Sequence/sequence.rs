use std::collections::HashMap;

use serde::{Deserialize, Serialize};


pub struct SequenceObj;



#[derive(Serialize, Deserialize,Clone)]
#[serde(rename_all = "PascalCase")]
pub struct Sequence {
    pub sequence_id: String,
    pub app_id: String,
    pub sequence_name: String,
    pub actions: Vec<String>,
    pub root_sequences: HashMap<String, String>,
    pub sub_sequences: HashMap<String, SubSequence>,
    pub next: Option<String>,
}

#[derive(Serialize, Deserialize,Clone)]
#[serde(rename_all = "PascalCase")]
pub struct SubSequence {
    pub sub_id: String,
    pub name: String,
    pub order: bool,
    pub actions: Vec<String>,
    pub next: Option<String>,
}


 