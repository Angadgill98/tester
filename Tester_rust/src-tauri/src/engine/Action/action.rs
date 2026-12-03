use serde::{Deserialize, Serialize};





#[derive(Serialize, Deserialize,Clone)]

pub struct Action{
    pub action_id:String,
    pub action_type:String
}

