use std::collections::HashMap;

use serde::Serialize;


#[derive(Clone,Serialize)]
pub struct F_ExecutionContext{
    pub execution_id:String,
    pub app_id:String,
    pub context_type:String,
    pub specialized_context:F_ExecutionContextType,
}

#[derive(Clone,Serialize)]
pub enum F_ExecutionContextType {
    F_SequenceExecutionContext(F_SequenceExecutionContext),
    
}

#[derive(Clone,Serialize)]
pub struct F_SequenceExecutionContext{
    pub visited_sequences:HashMap<String,String>,
    pub sequence_id:String,
    pub sequences:HashMap<String,F_SequenceContext>,
    pub order_of_execution:Vec<String>,
    pub execution_id:String
    // tester_id:Option<String>
}


#[derive(Clone,Serialize)]
pub struct F_SequenceContext{
    pub sequence_id:String,
    pub sequence_name:String,

    pub root_visited:HashMap<String,String>,

    pub root_sub_sequence:HashMap<String,Vec<String>>,//use this for order of executionas it dosent matter
    pub sub_sequences:HashMap<String,F_SubSequenceContext>,

    pub next_sequences:Option<String>,

    pub completed:bool,

    pub execution_id:String
    
}

#[derive(Clone,Serialize)]
pub struct F_SubSequenceContext{
    pub sub_id:String,
    pub sub_name:String,
    pub inorder:bool,
    pub action_context: Vec<F_ActionContext>,
    pub next:Option<String>,
    pub execution_id:String
}

#[derive(Clone,Serialize)]
pub struct F_ActionContext{
    pub action_id: String,
    pub action_type: String,
    pub execution_id:String
    
}