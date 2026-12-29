use std::{collections::HashMap, sync::{Arc, LazyLock}};
use serde_json::Value;
use tokio::{net::TcpStream};
use tokio_tungstenite::{
    WebSocketStream,
    MaybeTlsStream,
};
use tokio_util::sync::CancellationToken;

use crate::{db::DB, engine::{Action::{HttpAction::HttpAction, WsAction::WSAction}, Event::Event::EVENT_MANAGER, Execution::Execution::{ActionContext, SequenceContext, SequenceExecutionContext, SubSequenceContext}}};

type TokioRWLock<T> = tokio::sync::RwLock<T>;

 
pub type WsConnection = WebSocketStream<MaybeTlsStream<TcpStream>>;

#[derive(Default)]
pub struct Tester{
    pub tester_id:String,
    pub client: reqwest::Client,
    pub sequence_state: SequenceState,
    pub websocket_manager: HashMap<String, WsConnection>,
    pub cancelled_tokens:HashMap<String,CancellationToken>,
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
    pub fn new()->Self{
        Tester::default()
    }
}

pub static TESTER_MANAGER: LazyLock<TokioRWLock<TesterManager>> =
    LazyLock::new(|| {
        TokioRWLock::new(TesterManager {
            app_testers: HashMap::new(),
            testers: HashMap::new(),
        })
    });

pub struct TesterManager{
    app_testers:HashMap<String,String>,//appid andhte tester_id for it
    testers:HashMap<String,Arc<TokioRWLock<Tester>>>
}

impl TesterManager{
    pub fn provide_tester_seq(&mut self)->Arc<TokioRWLock<Tester>> {
        let tester_id = uuid::Uuid::new_v4().to_string();

        let mut tester=Tester::default();
        tester.tester_id = tester_id.clone();
        
        let tester = Arc::new(TokioRWLock::new(tester));
    
        self.testers.insert(tester_id, tester.clone());
        tester
    }

    pub fn provide_tester_temp_seq(&mut self, app_id: String) -> Arc<TokioRWLock<Tester>> {
        if let Some(tester_id) = self.app_testers.get(&app_id) {
            if let Some(tester) = self.testers.get(tester_id) {
                return tester.clone();
            }
        }
    
        let tester_id = uuid::Uuid::new_v4().to_string();
    
        let mut tester = Tester::default();
        tester.tester_id = tester_id.clone();
    
        let tester = Arc::new(TokioRWLock::new(tester));
    
        self.app_testers.insert(app_id, tester_id.clone());
        self.testers.insert(tester_id, tester.clone());
    
        tester
    }
}


impl Tester{
    pub async fn execute_sequence_execution_ctx(tester:Arc<TokioRWLock<Self>>,sequence_execution_context:Arc<TokioRWLock<SequenceExecutionContext>>){
            let tester=tester.clone();
            let sequence_execution_context=sequence_execution_context.clone();
            
            
            tokio::spawn(async move{
                let chain =Tester::get_seq_exe_chain(sequence_execution_context.clone()).await;
                for sequence_context in &chain {
                    let event=EVENT_MANAGER.read().await.create_event(format!(
                        "Startnig execution for the sequence {} and id is {}",sequence_context.read().await.sequence_name.clone(),sequence_context.read().await.sequence_id.clone()
                    ), 
                    sequence_context.read().await.clone().clean().await, 
                    format!("sequence_started"));
                    EVENT_MANAGER.read().await.send_event(sequence_context.read().await.execution_id.clone(), event).await;
                    
                    let seq_id=sequence_context.read().await.sequence_id.clone();
                    
                    sequence_execution_context.write().await.visited_sequences.insert(seq_id.clone(), seq_id.clone());
                    let sequence_context=sequence_context.clone();
                    
                    Tester::execute_sequence(tester.clone(), sequence_context).await;
                }
                    
            });
            
    }
   
}

impl Tester{
    async fn get_seq_exe_chain(sequences_context:Arc<TokioRWLock<SequenceExecutionContext>>) -> Vec<Arc<TokioRWLock<SequenceContext>>> {
        let sequences_context=sequences_context.read().await;
        let mut chain = Vec::new();
    
        for sequence_id in &sequences_context.order_of_execution {
            if let Some(sequence_ctx) = sequences_context.sequences.get(sequence_id) {
                chain.push(Arc::clone(sequence_ctx));
            }
        }
    
        chain
    }

    async fn get_sub_seq_chain(sequence_context:Arc<TokioRWLock<SequenceContext>>)-> Vec<Vec<Arc<TokioRWLock<SubSequenceContext>>>> {
    
        let guard = sequence_context.read().await;
        let mut result = Vec::new();
    
        for (_, sub_ids) in &guard.root_sub_sequence {
            let mut root_chain = Vec::new();
    
            for sub_id in sub_ids {
                if let Some(sub_context) = guard.sub_sequences.get(sub_id) {
                    root_chain.push(Arc::clone(sub_context));
                }
            }
    
            result.push(root_chain);
        }
    
        result
    }
}

impl Tester{

    async fn execute_sequence(tester:Arc<TokioRWLock<Self>>,sequence_context:Arc<TokioRWLock<SequenceContext>>){
        let chain=Tester::get_sub_seq_chain(sequence_context.clone()).await;
        for sub_chain in chain {
            // save root_sub as visited
            /////////////////////////////////////////////////////
            {
                let Some(first_sub_context) = sub_chain.first() else {
                        continue;
                    };
                
                let guard = first_sub_context.read().await;
                let root_id =guard.sub_id.clone();
                sequence_context.write().await.root_visited.insert(root_id.clone(), root_id.clone());
                drop(guard);
            }
            /////////////////////////////////////////////////////
            
            
            let tester=tester.clone();
            tokio::spawn(async move{
                Tester::execute_sub_sequences(tester, sub_chain)
            });
        }
        
    }

    async fn execute_sub_sequences(tester:Arc<TokioRWLock<Self>>,sub_sequence:Vec<Arc<TokioRWLock<SubSequenceContext>>>){
    
        let inorder = match sub_sequence.first() {
            Some(first) => first.read().await.inorder,
            None => return,
        };

        for sub_context in sub_sequence {
            let action_contexts = {
                let guard = sub_context.read().await;
               
                let event=EVENT_MANAGER.read().await.create_event(format!("Starting the root sub sequence"), guard.clone().clean().await, format!("root-sub-started"));
                
                guard.action_context.clone()
            };
    
            if inorder {
                // Execute actions sequentially
                for action_context in action_contexts {
                    Tester::execute_action_ctx(Arc::clone(&tester),&action_context).await;
                }
            } else {
                // Execute actions concurrently
                let mut tasks = tokio::task::JoinSet::new();
    
                for action_context in action_contexts {
                    let tester = Arc::clone(&tester);
    
                    tasks.spawn(async move {
                        Tester::execute_action_ctx(tester,&action_context).await;
                    });
                }
    
                while let Some(result) = tasks.join_next().await {
                    if let Err(error) = result {
                        eprintln!("Action task failed: {error}");
                    }
                }
            }
        }
    
    }
    
    async fn execute_action_ctx(tester:Arc<TokioRWLock<Self>>,action_context:&ActionContext){
        match action_context.action_type.as_str() {
            "http"=>{
                let http_action;
                match DB.action_obj.get_http_action(action_context.action_id.clone()).await {
                    Ok(action)=>{
                        http_action=action;
                    }
                    Err(e)=>{
                        
                    }
                };
            }
            "ws"=>{
                let ws_action;
                match DB.action_obj.get_http_action(action_context.action_id.clone()).await {
                    Ok(action)=>{
                        ws_action=action;
                    }
                    Err(e)=>{
                        
                    }
                };
            }
            _=>{
                
            }
        }
    }

    fn execute_http_action(tester:Arc<TokioRWLock<Self>>,http_action:&HttpAction){
        
    }

    fn execute_ws_action(tester:Arc<TokioRWLock<Self>>,ws_action:&WSAction){
        
    }
}       