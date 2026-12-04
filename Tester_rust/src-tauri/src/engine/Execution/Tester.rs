use std::{collections::HashMap, sync::{Arc, LazyLock}};
use serde_json::Value;
use tokio::net::TcpStream;
use tokio_tungstenite::{
    WebSocketStream,
    MaybeTlsStream,
};

use crate::engine::Execution::Execution::SequenceExecutionContext;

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
        for (sequence_id,sequence) in sequence_context.sequences{
            let sequence_lock=sequence.write().await;
            sequence_lock.
        }
    }

    fn prep_sequence_query(){
        
    }
}