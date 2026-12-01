use std::{collections::HashMap, sync::Arc};

use tokio_util::sync::CancellationToken;

use crate::{db::Database, engine::{Cache::Cache::GLOBAL_CACHE, Sequence::sequence::{SubSequence}}};

type TokioRWLock<T> = tokio::sync::RwLock<T>;

struct ExecutionManager {
    application_execution_context:  HashMap<String, Vec<String> >,//appid and hte executiosn it currently has  
    execution_context: HashMap<String,ExecutionContext>,
}
//abstraction them
impl ExecutionManager {

    fn new()->Self{
        Self{
            application_execution_context:HashMap::new(),
            execution_context:HashMap::new()
        }
    }
    
    pub fn create_execution_context(&mut self,app_id: String,context_type:String)->Result< String, String>{
        
        match ExecutionContext::create_execution_context(context_type){
            Ok(ctx) => {
                let execution_id = ctx.execution_id.clone();
            
                self.application_execution_context
                    .entry(app_id)
                    .or_default()
                    .push(execution_id.clone());
            
                self.execution_context.insert(execution_id.clone(), Arc::new(TokioRWLock::new(ctx)));

                Ok(execution_id.clone())
                
            }
            Err(e)=>{
                Err(e)
            }
        }
    }

    pub fn execute_context(&self,execution_id:String){
        let Some(mut ctx) = self.execution_context.get(&execution_id).cloned() else {
            return;
        };




        match ctx.context_type.as_str(){
            "sequence"=>{
                ctx.execute_sequence_context();
            }
            _=>{
                
            }
        }
    }

    


}

struct ExecutionContext{
    execution_id:String,
    cancellation_token: tokio_util::sync::CancellationToken,
    context_type:String,
    context:Option<ExecutionContextType>,
}

impl ExecutionContext {
    fn create_execution_context(context_type:String)->Result<ExecutionContext, String> {
        let mut execution_context=ExecutionContext {
            execution_id: uuid::Uuid::new_v4().to_string(),
            cancellation_token: tokio_util::sync::CancellationToken::new(),
            context_type:context_type.clone(),
            context: None,
        };
        match context_type.as_str() {
            "sequence" => {
                execution_context.context = None;
                Ok(execution_context)
            }
            _ => {
                return Err(format!("Invalid execution type: {}", context_type));
            }
        }    
    }  
   
    async fn execute_sequence_context(&mut self){
        
    }
    
}

enum ExecutionContextType{
    SequenceExecutionContext(SequenceExecutionContext)
}


struct SequenceExecutionContext{
    visited_sequences:HashMap<String,String>,
    sequence_id:String,
    sequences:HashMap<String,SequenceContext>,
    //tester
}


impl SequenceExecutionContext {
    async fn create_sequence_execution_context(sequence_id: String,db:&Database) -> Result<Self, String> {
        let mut context = Self {
            visited_sequences: HashMap::new(),
            sequence_id: sequence_id.clone(),
            sequences: HashMap::new(),
        };
    
        let mut next_sequence_id = Some(sequence_id);
    
        while let Some(current_sequence_id) = next_sequence_id {
            if context.visited_sequences.contains_key(&current_sequence_id) {
                break;
            }
                
            let (seq_context, next_id) =SequenceContext::create_sequence_context(
                    current_sequence_id.clone(),
                    db,
                )
                .await?;

            context.visited_sequences.insert(
                current_sequence_id.clone(),
                current_sequence_id.clone(),
            );
    
            context.sequences.insert(current_sequence_id, seq_context);
    
            next_sequence_id = next_id;
        }
    
        Ok(context)
    }

    
}

struct SequenceContext{
    sequence_id:String,
    sequence_name:String,

    root_visited:HashMap<String,String>,
    
    root_sub_sequence:HashMap<String,String>,
    sub_sequences:HashMap<String,SubSequenceContext>,
    
    cancellation_token: tokio_util::sync::CancellationToken,
    next_sequences:Option<String>,
    
    completed:bool,
}

impl SequenceContext{
    async fn create_sequence_context(sequence_id:String,db:&Database) -> Result<(SequenceContext, Option<String>), String> {
        let sequence = {
            let cache = GLOBAL_CACHE.read().await;
            cache.get_sequence(&sequence_id)
        };
    
        let sequence = match sequence {
            Some(sequence) => sequence,
    
            None => {
                let sequence = db.sequence_obj
                    .get_sequence(sequence_id.clone())
                    .await?;
    
                let cache = GLOBAL_CACHE.read().await;
                cache.add_sequence(sequence_id.clone(), sequence.clone());
    
                sequence
            }
        };
    
        let next_sequence_id = sequence.next.clone();
    
        let mut context = SequenceContext {
            sequence_id,
            sequence_name: sequence.sequence_name,
            root_visited: HashMap::new(),
            root_sub_sequence: sequence.root_sequences.clone(),
            sub_sequences: HashMap::new(),
            cancellation_token: CancellationToken::new(),
            next_sequences: next_sequence_id.clone(),
            completed: false,
        };
        
        for (key, sub_sequence) in sequence.sub_sequences {
            let sub_context =
                SubSequenceContext::create_sub_sequence(sub_sequence).await?;
        
            context.sub_sequences.insert(key, sub_context);
        }
        
        Ok((context, next_sequence_id))
    }
}


struct SubSequenceContext{
    sub_id:String,
    sub_name:String,
    action_context: Vec<ActionContext>,
    cancellation_token: tokio_util::sync::CancellationToken,
}

impl SubSequenceContext{
    async fn create_sub_sequence(sub_sequence:SubSequence)-> Result<Self, String> {
        let mut context = SubSequenceContext {
            sub_id: sub_sequence.sub_id,
            sub_name: sub_sequence.name,
            action_context: Vec::new(),
            cancellation_token: CancellationToken::new(),
        };

        for action_id in sub_sequence.actions {
            let action_context =
                ActionContext::create_action_context(action_id).await?;

            context.action_context.push(action_context);
        }

        Ok(context)
    }
}
struct ActionContext{
    action_id: String,
    action_type: String,
    cancellation_token: tokio_util::sync::CancellationToken,
}

impl ActionContext{
    async fn create_action_context(action_id: String) -> Result<Self, String> {
        let cache = GLOBAL_CACHE.read().await;

        let action = cache
            .get_action(&action_id)
            .ok_or_else(|| format!("Action not found: {}", action_id))?;

        Ok(Self {
            action_id,
            action_type: action.action_type.clone(),
            cancellation_token: tokio_util::sync::CancellationToken::new(),
        })
    }
}