use std::{collections::HashMap, sync::{Arc, LazyLock}};

use tokio_util::sync::CancellationToken;

use crate::{db::Database, 
    engine::{
        Action::action::Action, 
        Cache::Cache::GLOBAL_CACHE, 
        Event::Event::EVENT_MANAGER, 
        Execution::{Frontend::{F_ActionContext, F_ExecutionContext, F_ExecutionContextType, F_SequenceContext, F_SequenceExecutionContext, F_SubSequenceContext}, 
            Tester::{TESTER_MANAGER, Tester}}, 
        Sequence::sequence::SubSequence}
};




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

    pub async fn create_sequence_execution_contest(sequence_id:String,execution_id:String,db:Database)->Result<ExecutionContextType,String>{
        let ctx = SequenceExecutionContext::create_sequence_execution_context(
            sequence_id,
            execution_id,
            &db,
        )
        .await?;
    
        Ok(ExecutionContextType::SequenceExecutionContext(
            Arc::new(TokioRWLock::new(ctx)),
        ))
    }

    pub async fn execute_context(context_id: String) {
        let manager = EXECUTION_MANAGER.read().await;
    
        let execution_context = match manager.execution_context.get(&context_id) {
            Some(ctx) => Arc::clone(ctx),
            None => return,
        };

        EVENT_MANAGER.write().await.create_event_collector(execution_context.execution_id.clone());
        
    
        // Release manager lock
        drop(manager);
    
        match &execution_context.specialized_context {
            ExecutionContextType::SequenceExecutionContext(context) => {
                let tester = TESTER_MANAGER
                    .write()
                    .await
                    .provide_tester_seq();

                let event=EVENT_MANAGER.read().await.create_event(format!("Starting the execution of the sequence"),execution_context.clean().await, format!("execution-started"));

                EVENT_MANAGER.read().await.send_event(context.read().await.execution_id.clone(), event).await;
                
                Tester::execute_sequence_execution_ctx(
                    tester,
                    Arc::clone(context),
                ).await;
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
    pub specialized_context:ExecutionContextType,
}

impl ExecutionContext {
    fn create_execution_context(context_type:String,app_id:String,specialized_context:ExecutionContextType)->ExecutionContext {
        let execution_context=ExecutionContext {
            app_id,
            execution_id: uuid::Uuid::new_v4().to_string(),
            cancellation_token: tokio_util::sync::CancellationToken::new(),
            context_type:context_type.clone(),
            specialized_context: specialized_context,
        };
        execution_context
    }

    async fn clean(&self) -> F_ExecutionContext {
        let specialized_context = match &self.specialized_context {
            ExecutionContextType::SequenceExecutionContext(context) => {
                let context = context.read().await.clone();
                let clean_context = context.clean().await;
    
                F_ExecutionContextType::F_SequenceExecutionContext(clean_context)
            }
        };
    
        F_ExecutionContext {
            execution_id: self.execution_id.clone(),
            app_id: self.app_id.clone(),
            context_type: self.context_type.clone(),
            specialized_context,
        }
    }
}

#[derive(Clone)]
pub enum ExecutionContextType{
    SequenceExecutionContext(Arc<TokioRWLock<SequenceExecutionContext>>),
}

#[derive(Clone)]
pub struct SequenceExecutionContext{
    pub visited_sequences:HashMap<String,String>,
    pub sequence_id:String,
    pub sequences:HashMap<String,Arc<TokioRWLock<SequenceContext>>>,
    pub order_of_execution:Vec<String>,
    pub execution_id:String
    // tester_id:Option<String>
}


impl SequenceExecutionContext {
    async fn create_sequence_execution_context(sequence_id: String,execution_id:String,db:&Database) -> Result<Self, String> {

        let mut context = Self {
            visited_sequences: HashMap::new(),
            sequence_id: sequence_id.clone(),
            sequences: HashMap::new(),
            order_of_execution:Vec::new(),
            execution_id:execution_id.clone()
            // tester_id:None
        };

        let mut next_sequence_id = Some(sequence_id);

        while let Some(current_sequence_id) = next_sequence_id {
            if context.visited_sequences.contains_key(&current_sequence_id) {
                break;
            }

            let (seq_context, next_id) =SequenceContext::create_sequence_context(
                    current_sequence_id.clone(),
                    execution_id.clone(),
                    db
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

    pub async fn clean(&self) -> F_SequenceExecutionContext {
        let mut clean_sequences = HashMap::new();
    
        for (key, sequence) in &self.sequences {
            let sequence_context = sequence.read().await.clone();
    
            let clean_seq_ctx = sequence_context.clean().await;
    
            clean_sequences.insert(key.clone(), clean_seq_ctx);
        }
    
        F_SequenceExecutionContext {
            visited_sequences: self.visited_sequences.clone(),
            sequence_id: self.sequence_id.clone(),
            sequences: clean_sequences,
            order_of_execution: self.order_of_execution.clone(),
            execution_id: self.execution_id.clone(),
        }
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

    pub execution_id:String
    
}

impl SequenceContext{
    async fn create_sequence_context(sequence_id:String,execution_id:String,db:&Database) -> Result<(SequenceContext, Option<String>), String> {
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
            execution_id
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

    pub async fn clean(&self) -> F_SequenceContext {
        let mut clean_sub_sequences = HashMap::new();

        for (key, sub_sequence) in &self.sub_sequences {
            let sub_sequence = sub_sequence.read().await.clone();

            let clean_sub_sequence = sub_sequence.clean().await;

            clean_sub_sequences.insert(key.clone(), clean_sub_sequence);
        }

        F_SequenceContext {
            sequence_id: self.sequence_id.clone(),
            sequence_name: self.sequence_name.clone(),
            root_visited: self.root_visited.clone(),
            root_sub_sequence: self.root_sub_sequence.clone(),
            sub_sequences: clean_sub_sequences,
            next_sequences: self.next_sequences.clone(),
            completed: self.completed,
            execution_id: self.execution_id.clone(),
        }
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
    pub execution_id:String
}

impl SubSequenceContext{
    async fn create_sub_sequence(sub_sequence:SubSequence,execution_id:String,db:&Database)-> Result<Self, String> {
        let mut context = SubSequenceContext {
            sub_id: sub_sequence.sub_id,
            sub_name: sub_sequence.name,
            inorder:sub_sequence.order,
            action_context: Vec::new(),
            next:sub_sequence.next,
            cancellation_token: CancellationToken::new(),
            execution_id:execution_id.clone()
            
        };

        for action_id in sub_sequence.actions {
            let action_context =
                ActionContext::create_action_context(action_id.clone(),execution_id.clone(),db).await?;

            context.action_context.push(action_context);
        }

        Ok(context)
    }

    pub async fn clean(&self) -> F_SubSequenceContext {
        let mut clean_actions = Vec::new();

        for action in &self.action_context {
            let clean_action = action.clean().await;
            clean_actions.push(clean_action);
        }

        F_SubSequenceContext {
            sub_id: self.sub_id.clone(),
            sub_name: self.sub_name.clone(),
            inorder: self.inorder,
            action_context: clean_actions,
            next: self.next.clone(),
            execution_id: self.execution_id.clone(),
        }
    }
}

#[derive(Clone)]
pub struct ActionContext{
    pub action_id: String,
    pub action_type: String,
    pub cancellation_token: tokio_util::sync::CancellationToken,
    pub execution_id:String
    
}

impl ActionContext{
    async fn create_action_context(action_id: String,execution_id:String,db:&Database) -> Result<Self, String> {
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
            execution_id
        })
    }

    pub async fn clean(&self) -> F_ActionContext {
        F_ActionContext {
            action_id: self.action_id.clone(),
            action_type: self.action_type.clone(),
            execution_id: self.execution_id.clone(),
        }
    }
}



