use std::{collections::HashMap, sync::{Arc, LazyLock}};
use serde_json::Value;
use tokio::{net::TcpStream, spawn};
use tokio_tungstenite::{
    WebSocketStream,
    MaybeTlsStream,
};

use crate::{db::DB, engine::{Action::{HttpAction::HttpAction, WsAction::WSAction}, Execution::Execution::{ActionContext, SequenceExecutionContext}}};

type TokioRWLock<T> = tokio::sync::RwLock<T>;


pub type WsConnection = WebSocketStream<MaybeTlsStream<TcpStream>>;

#[derive(Default)]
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

struct TesterManager{
    app_testers:HashMap<String,String>,//appid andhte tester_id for it
    testers:HashMap<String,Arc<TokioRWLock<Tester>>>
}

impl TesterManager{
    pub fn provide_tester_seq(&mut self, app_id: String)->Arc<TokioRWLock<Tester>> {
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
    pub async fn ExecuteSequence(&mut self,sequence_context:&mut SequenceExecutionContext){
        for (sequence_id,sequence_ctx) in &sequence_context.sequences{
            let sequence_lock=sequence_ctx.write().await;
            let sequence;
            match DB.sequence_obj.get_sequence(sequence_id.clone()).await{
              Ok(seq)=>{
                  sequence=seq;
              }  
              Err(e)=>{
                  continue;
              }
            };
            sequence_ctx.write().await.root_visited.insert(sequence.sequence_id.clone(),sequence.sequence_id.clone() );
            for (sequence_id,_) in &sequence_ctx.read().await.root_sub_sequence{
                if let Some(root_sub_sequence_ctx)=sequence_ctx.read().await.sub_sequences.get(sequence_id){
                    let sub_ctx_clone=root_sub_sequence_ctx.clone();
                    tokio::spawn(async move{//all root sub seq will start execiting
                        let sub_guard=sub_ctx_clone.read().await;
                        if sub_guard.inorder {//if true execute sequentailly ,false spawn task 
                            for action_context in &sub_guard.action_context{
                                
                            }
                        }else{
                            tokio::spawn(async move {
                                
                            });
                        }
                    });
                    
                }
            }
        }
    }

    fn execute_root_sequence(&mut self){
        
    }

    async fn execute_action(&mut self,action_context:&ActionContext){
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

    fn execute_http_action(&mut self,http_action:&HttpAction){
        
    }

    fn prep_sequence_query(&mut self,ws_action:&WSAction){
        
    }
}