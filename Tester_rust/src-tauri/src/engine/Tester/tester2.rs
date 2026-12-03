use std::{collections::HashMap, sync::Arc};

use serde_json::Value;
use tokio_util::sync::CancellationToken;

use crate::{db::Database, engine::{Action::action::Action, Cache::Cache::GLOBAL_CACHE, Sequence::sequence::SubSequence}};

use tokio_tungstenite::{
    WebSocketStream,
    MaybeTlsStream,
};
use tokio::net::TcpStream;


type TokioRWLock<T> = tokio::sync::RwLock<T>;

struct ExecutionManager {
    application_execution_context:  HashMap<String, Vec<String> >,//appid and hte executiosn it currently has
    execution_context: HashMap<String,Arc<TokioRWLock<ExecutionContext>>>,
    cancelled_tokens:HashMap<String,CancellationToken>,
    tester_manager:TesterManager
}
//abstraction them
impl ExecutionManager {

    fn new()->Self{
        Self{
            application_execution_context:HashMap::new(),
            execution_context:HashMap::new(),
            cancelled_tokens:HashMap::new(),
            tester_manager:TesterManager::new()
        }
    }

    pub fn create_execution_context(&mut self,context_type:String)->Result< ExecutionContext, String>{
        ExecutionContext::create_execution_context(context_type)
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

    pub async fn save_context(&mut self,mut execution_ctx:ExecutionContext,specialised_ctx:ExecutionContextType,app_id:String){
        let execution_id = execution_ctx.execution_id.clone();
        
        self.application_execution_context
            .entry(app_id)
            .or_insert_with(Vec::new)
            .push(execution_id.clone());
        
        execution_ctx.context = Some(specialised_ctx);

        self.register_cancellation_tokens(&execution_ctx);
        
        self.execution_context.insert(
            execution_ctx.execution_id.clone(),
            Arc::new(TokioRWLock::new(execution_ctx)),
        );
        
    }

    fn register_cancellation_tokens(&mut self,execution: &ExecutionContext, ) {
            match &execution.context {
                Some(ExecutionContextType::SequenceExecutionContext(sequence_ctx)) => {
                    let tokens = sequence_ctx.collect_cancellation_tokens();
    
                    for token in tokens {
                        self.cancelled_tokens.insert(
                            execution.execution_id.clone(),
                            token,
                        );
                    }
                }
                None => {}
            }
        }
    
    pub async fn execute_context(&mut self,execution_id:String)-> Result<(), String> {
        let execution = self.execution_context
            .get(&execution_id)
            .cloned()
            .ok_or_else(|| format!("Execution not found: {}", execution_id))?;

        let execution=execution.clone();

        let cancellation_token = execution.read().await.cancellation_token.clone();
        let specialized_ctx=execution.read().await.context.clone();
        if let Some(specialised_ctx) = &specialized_ctx {
            match specialised_ctx {
                ExecutionContextType::SequenceExecutionContext(sequence_ctx) => {
                    let tester=self.tester_manager.provide_tester_for_seq_exe();
                    tokio::spawn(async move {
                        tokio::select! {
                            _ = cancellation_token.cancelled() => {
                                // Execution cancelled
                            }
        
                            _ = async move {
                                // Start sequence execution here
                                
                                let ctx=execution;
                            } => {}
                        }
                    });
                }
                _=>{
                    return Err(format!(
                        "Unsupported execution context type: {}",
                        execution_id
                    ));
                }
            };
            Ok(())
        }else{
            Err(format!(
                "Execution context not initialized: {}",
                execution_id
            ))
        }
        
    }

}

#[derive(Clone)]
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

}
#[derive(Clone)]
enum ExecutionContextType{
    SequenceExecutionContext(SequenceExecutionContext)
}

#[derive(Clone)]
struct SequenceExecutionContext{
    visited_sequences:HashMap<String,String>,
    sequence_id:String,
    sequences:HashMap<String,SequenceContext>,
    // tester_id:Option<String>
}


impl SequenceExecutionContext {
    fn collect_cancellation_tokens(&self) -> Vec<CancellationToken> {
        let mut tokens = Vec::new();

        for sequence in self.sequences.values() {
            tokens.push(sequence.cancellation_token.clone());

            for sub_sequence in sequence.sub_sequences.values() {
                tokens.push(sub_sequence.cancellation_token.clone());

                for action in &sub_sequence.action_context {
                    tokens.push(action.cancellation_token.clone());
                }
            }
        }

        tokens
    }

    async fn create_sequence_execution_context(sequence_id: String,db:&Database) -> Result<Self, String> {

        let mut context = Self {
            visited_sequences: HashMap::new(),
            sequence_id: sequence_id.clone(),
            sequences: HashMap::new(),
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

            context.sequences.insert(current_sequence_id, seq_context);

            next_sequence_id = next_id;
        }

        Ok(context)
    }

}

#[derive(Clone)]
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
                SubSequenceContext::create_sub_sequence(sub_sequence,db).await?;

            context.sub_sequences.insert(key, sub_context);
        }

        Ok((context, next_sequence_id))
    }
}

#[derive(Clone)]
struct SubSequenceContext{
    sub_id:String,
    sub_name:String,
    inorder:bool,
    action_context: Vec<ActionContext>,
    cancellation_token: tokio_util::sync::CancellationToken,
}

impl SubSequenceContext{
    async fn create_sub_sequence(sub_sequence:SubSequence,db:&Database)-> Result<Self, String> {
        let mut context = SubSequenceContext {
            sub_id: sub_sequence.sub_id,
            sub_name: sub_sequence.name,
            inorder:sub_sequence.order,
            action_context: Vec::new(),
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
struct ActionContext{
    action_id: String,
    action_type: String,
    cancellation_token: tokio_util::sync::CancellationToken,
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



struct TesterManager{
    app_testers:HashMap<String,String>,//appid andhte tester_id for it
    tester:HashMap<String,Arc<TokioRWLock<Tester>>>
}

impl TesterManager {
    pub fn new() -> Self {
        Self {
            app_testers: HashMap::new(),
            tester: HashMap::new(),
        }
    }
}

impl TesterManager{
    pub fn provide_tester_for_seq_exe(&mut self) -> Arc<TokioRWLock<Tester>> {
        let new_tester = Tester::new();
        let tester_id = new_tester.tester_id.clone();

        let new_tester=Arc::new(TokioRWLock::new(new_tester));
        
        self.tester.insert(tester_id.clone(),  new_tester.clone());

        new_tester
    }

    pub fn provide_tester_for_temp_seq(&mut self, app_id: String) -> String {
        if let Some(tester_id) = self.app_testers.get(&app_id) {
            return tester_id.clone();
        }

        let new_tester = Tester::new();
        let tester_id = new_tester.tester_id.clone();

        self.tester.insert(tester_id.clone(), Arc::new(TokioRWLock::new(new_tester)));
        self.app_testers.insert(app_id, tester_id.clone());

        tester_id
    }

    pub fn execute_sequence_execution_context(&self,ctx:&SequenceExecutionContext){

    }

}



pub type WsConnection = WebSocketStream<MaybeTlsStream<TcpStream>>;
struct Tester{
    pub tester_id:String,
    pub client: reqwest::Client,
    pub sequence_state: SequenceState,
    pub websocket_manager: HashMap<String, WsConnection>,
}

#[derive(Default)]
pub struct SequenceState {
    pub state: HashMap<i64, Vec<ActionResponse>>,
    pub order: Vec<i64>,
    pub custom_data: HashMap<String, Value>,
}

#[derive(Default)]
pub struct ActionResponse {
    pub success: bool,
    pub message: String,
    pub body: String,
    pub status_code: u16,
    pub status: String,
    pub headers: HashMap<String, Vec<String>>,
    pub cookies: Vec<Cookie>,
    pub data: HashMap<String, Value>,
}

#[derive(Default)]
pub struct Cookie {
    pub name: String,
    pub value: String,
}

impl Tester{
    pub fn new() -> Self {
        Self {
            tester_id: uuid::Uuid::new_v4().to_string(),
            client: reqwest::Client::new(),
            sequence_state: SequenceState::default(),
            websocket_manager: HashMap::new(),
        }
    }

    pub async fn execute_execution_context(&self,execution_ctx:Arc<TokioRWLock<ExecutionContext>>){
        let specialised_ctx = {
                let ctx = execution_ctx.read().await;
                ctx.context.clone()
            };
        
            if let Some(specialised_ctx) = specialised_ctx {
                match specialised_ctx {
                    ExecutionContextType::SequenceExecutionContext(sequence_ctx) => {
                        // Execute sequence context

                    }
                }
            }
    }
}

impl Tester{
    fn execute_seq_exe_ctx(&mut self,ctx:&SequenceExecutionContext ){
        let sequence=ctx.sequences.get(&ctx.sequence_id).unwrap();

        
        for (sequence_id,sequence_context) in &ctx.sequences{
            
        }
    }

    fn execute_sequence(sequence_context:&SequenceContext){
        
    }
}

