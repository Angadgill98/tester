use std::{collections::HashMap, sync::{Arc, LazyLock}};

use tokio_util::sync::CancellationToken;

use crate::{db::Database, engine::{Action::action::Action, Cache::Cache::GLOBAL_CACHE, Execution::Tester::{TESTER_MANAGER, Tester}, Sequence::sequence::SubSequence}};




type TokioRWLock<T> = tokio::sync::RwLock<T>;


struct ExecutionManager {
    application_execution_context:  HashMap<String, Vec<String>>,//appid and hte executiosn it currently has
    execution_context: HashMap<String,Arc<ExecutionContext>>,
}

pub static EXECUTION_MANAGER: LazyLock<TokioRWLock<ExecutionManager>> =
    LazyLock::new(|| {
        TokioRWLock::new(ExecutionManager {
            application_execution_context: HashMap::new(),
            execution_context: HashMap::new(),
        })
    });

impl ExecutionManager {

    fn new()->Self{
        Self{
            application_execution_context:HashMap::new(),
            execution_context:HashMap::new(),
        }
    }

    pub async fn create_execution_context(context_type:String,app_id:String,specialized_context:ExecutionContextType)->String{
        let execution_context=ExecutionContext::create_execution_context(context_type,app_id,specialized_context);
        let execution_id=execution_context.execution_id.clone();
        {
            let mut manager = EXECUTION_MANAGER.write().await;
            manager.execution_context.insert(execution_id.clone(), Arc::new(execution_context));
        }
        execution_id
    }

    pub async fn create_sequence_execution_contest(sequence_id:String,db:Database)->Result<ExecutionContextType,String>{
        match SequenceExecutionContext::create_sequence_execution_context(sequence_id, &db).await{
            Ok(ctx)=>{
                Ok(ExecutionContextType::SequenceExecutionContext(ctx))
            }
            Err(e)=>{
                Err(e)
            }
        }
    }

    pub async fn execute_context(context_id:String){
        let manager = EXECUTION_MANAGER.read().await;
        
        let execution_context = match manager.execution_context.get(&context_id) {
            Some(ctx) => Arc::clone(ctx),
            None => return,
        };

        match execution_context.context_type.as_str() {
            "sequence"=>{
                let context_type = {
                    let guard = execution_context.specialized_context.read().await;
                    guard.clone()
                };
        
                if let ExecutionContextType::SequenceExecutionContext(specialized_context) = context_type {
                    let tester = TESTER_MANAGER.write().await.provide_tester_seq();
                
                    let context = Arc::new(TokioRWLock::new(specialized_context));
                
                    Tester::execute_sequence_execution_ctx(
                        tester,
                        Arc::clone(&context),
                    ).await;
                
                    let updated_context = {
                        let guard = context.read().await;
                        guard.clone()
                    };
                
                    let mut guard = execution_context.specialized_context.write().await;
                
                    *guard = ExecutionContextType::SequenceExecutionContext(updated_context);
                }else{
                    
                }
            }
            _=>{
                
            }
        }
       
        let mut guard = execution_context.specialized_context.write().await;
        
        match &mut *guard {
            ExecutionContextType::SequenceExecutionContext(specialized_context) => {
                // Handle sequence execution
                let tester=TESTER_MANAGER.write().await.provide_tester_seq();
                let ctx=Arc::new(TokioRWLock::new(specialized_context.clone()));
                Tester::execute_sequence_execution_ctx(tester,ctx.clone());
                let updated_special_context=ExecutionContextType::SequenceExecutionContext(specialized_context.clone());
                
            }
        }
    }
}


#[derive(Clone)]
pub struct ExecutionContext{
    pub execution_id:String,
    pub app_id:String,
    pub cancellation_token: tokio_util::sync::CancellationToken,
    pub context_type:String,
    pub specialized_context:Arc<TokioRWLock<ExecutionContextType>>,
}

impl ExecutionContext {
    fn create_execution_context(context_type:String,app_id:String,specialized_context:ExecutionContextType)->ExecutionContext {
        let execution_context=ExecutionContext {
            app_id,
            execution_id: uuid::Uuid::new_v4().to_string(),
            cancellation_token: tokio_util::sync::CancellationToken::new(),
            context_type:context_type.clone(),
            specialized_context: Arc::new(TokioRWLock::new(specialized_context)),
        };
        execution_context
    }
}

#[derive(Clone)]
pub enum ExecutionContextType{
    SequenceExecutionContext(SequenceExecutionContext)
}

#[derive(Clone)]
pub struct SequenceExecutionContext{
    pub visited_sequences:HashMap<String,String>,
    pub sequence_id:String,
    pub sequences:HashMap<String,Arc<TokioRWLock<SequenceContext>>>,
    pub order_of_execution:Vec<String>
    // tester_id:Option<String>
}


impl SequenceExecutionContext {
    async fn create_sequence_execution_context(sequence_id: String,db:&Database) -> Result<Self, String> {

        let mut context = Self {
            visited_sequences: HashMap::new(),
            sequence_id: sequence_id.clone(),
            sequences: HashMap::new(),
            order_of_execution:Vec::new(),
            // tester_id:None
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

            context.order_of_execution.push(current_sequence_id.clone());
            
            context.sequences.insert(current_sequence_id, Arc::new(TokioRWLock::new(seq_context)));

            next_sequence_id = next_id;
        }

        Ok(context)
    }

}

#[derive(Clone)]
pub struct SequenceContext{
    pub sequence_id:String,
    pub sequence_name:String,

    pub root_visited:HashMap<String,String>,

    pub root_sub_sequence:HashMap<String,Vec<String>>,//use this for order of executionas it dosent matter
    pub sub_sequences:HashMap<String,Arc<TokioRWLock<SubSequenceContext>>>,

    pub cancellation_token: tokio_util::sync::CancellationToken,
    pub next_sequences:Option<String>,

    pub completed:bool,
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
            root_sub_sequence: HashMap::new(),
            sub_sequences: HashMap::new(),
            cancellation_token: CancellationToken::new(),
            next_sequences: next_sequence_id.clone(),
            completed: false,
        };

        // for (key, sub_sequence) in sequence.sub_sequences {
        //     let sub_context =
        //         SubSequenceContext::create_sub_sequence(sub_sequence,db).await?;

        //     context.sub_sequences.insert(key, Arc::new(TokioRWLock::new(sub_context)));
        // }

        for (root_id, _) in &sequence.root_sequences {
            let mut current_id = Some(root_id.clone());
            let mut ordered_sub_sequences = Vec::new();
        
            while let Some(sub_id) = current_id {
                let sub_sequence = match sequence.sub_sequences.get(&sub_id) {
                    Some(sub) => sub,
                    None => break,
                };
        
                ordered_sub_sequences.push(sub_id);
        
                current_id = sub_sequence.next.clone();
            }
        
            context.root_sub_sequence.insert(
                root_id.clone(),
                ordered_sub_sequences,
            );
        }

        Ok((context, next_sequence_id))
    }
}

#[derive(Clone)]
pub struct SubSequenceContext{
    pub sub_id:String,
    pub sub_name:String,
    pub inorder:bool,
    pub action_context: Vec<ActionContext>,
    pub next:Option<String>,
    pub cancellation_token: tokio_util::sync::CancellationToken,
}

impl SubSequenceContext{
    async fn create_sub_sequence(sub_sequence:SubSequence,db:&Database)-> Result<Self, String> {
        let mut context = SubSequenceContext {
            sub_id: sub_sequence.sub_id,
            sub_name: sub_sequence.name,
            inorder:sub_sequence.order,
            action_context: Vec::new(),
            next:sub_sequence.next,
            cancellation_token: CancellationToken::new(),
        };

        for action_id in sub_sequence.actions {
            let action_context =
                ActionContext::create_action_context(action_id.clone(),db).await?;

            context.action_context.push(action_context);
        }

        Ok(context)
    }
}

#[derive(Clone)]
pub struct ActionContext{
    pub action_id: String,
    pub action_type: String,
    pub cancellation_token: tokio_util::sync::CancellationToken,
}

impl ActionContext{
    async fn create_action_context(action_id: String,db:&Database) -> Result<Self, String> {
        let action = {
            let cache = GLOBAL_CACHE.read().await;
            cache.get_action(&action_id)
        };

        let action = match action {
            Some(action) => action,
            None => {
                let (action_id, action_type) =
                    db.action_obj.get_action(action_id.clone()).await?;
                Action {
                    action_id,
                    action_type,
                }
            }
        };


        Ok(Self {
            action_id,
            action_type: action.action_type.clone(),
            cancellation_token: tokio_util::sync::CancellationToken::new(),
        })
    }
}



