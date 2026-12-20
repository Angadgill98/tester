// use std::{collections::HashMap, sync::Arc};

// use serde_json::Value;
// use tokio_tungstenite::{
//     WebSocketStream,
//     MaybeTlsStream,
// };

// use tokio::net::TcpStream;
// use tokio_util::sync::CancellationToken;

// use crate::engine::{Action, Application, Sequence};

// pub type WsConnection = WebSocketStream<MaybeTlsStream<TcpStream>>;

// pub struct SequenceState {
//     pub state: HashMap<i64, Vec<ActionResponse>>,
//     pub order: Vec<i64>,
//     pub custom_data: HashMap<String, Value>,
// }

// pub struct ActionResponse {
//     pub success: bool,
//     pub message: String,
//     pub body: String,
//     pub status_code: u16,
//     pub status: String,
//     pub headers: HashMap<String, Vec<String>>,
//     pub cookies: Vec<Cookie>,
//     pub data: HashMap<String, Value>,
// }

// pub struct Cookie {
//     pub name: String,
//     pub value: String,
// }


// type TokioRWLock<T> = tokio::sync::RwLock<T>;

// struct ExecutionManager {
//     application_execution_context:  TokioRWLock<HashMap<String, Vec<String> >>,//appid and hte executiosn it currently has  
//     execution_context: TokioRWLock<HashMap<String,Arc<TokioRWLock<ExecutionContext>>>>,
// }

// impl ExecutionManager{    
//     pub async fn ExecuteSequence(self:&Arc<ExecutionManager>,app_id:String,sequence_id:String){
//         let (execution_id,cancellation_token)=self.CreateExecutionContext(app_id).await;
//         let sequence_execution_context=self.CreateSequenceExecutionContext(sequence_id);

//         let execution_context = self.execution_context
//                 .read()
//                 .await
//                 .get(&execution_id)
//                 .cloned(); 
         
//         if let Some(execution_context) = execution_context {
//             let mut context = execution_context.write().await;
    
//             context.context = Some(
//                 ExecutionContextType::SequenceExecutionContext(sequence_execution_context)
//             );
//         }
        
//         let manager =Arc::clone(self);
//         tokio::spawn(async move {
//             tokio::select! {
//                 _ = cancellation_token.cancelled() => {
//                     println!("Execution cancelled");
//                 }
                
//                 result = manager.HandleExecutionContext(execution_id) => {
//                     println!("Execution completed: {:?}", result);
//                 }
//             }
//         });
//     }
// }

// impl ExecutionManager{
//     fn CreateAppExecutionMap(&self,app_id:String){
//         self.application_execution_context.ex
//     }
    
//     async fn CreateExecutionContext(&self,app_id:String)->(String, CancellationToken){
//         let execution_id = uuid::Uuid::new_v4().to_string();
//         let cancellation_token = CancellationToken::new();
    
//         let context = ExecutionContext {
//             execution_id: execution_id.clone(),
//             context_type: "sequence".to_string(),
//             app_id: app_id.clone(),
//             cancellation_token: cancellation_token.clone(),
//             context: None,
//         };
    
//         // Store execution ID under the application.
//         self.application_execution_context
//             .write()
//             .await
//             .entry(app_id)
//             .or_insert_with(Vec::new)
//             .push(execution_id.clone());
    
//         // Wrap and store the execution context.
//         let context = Arc::new(TokioRWLock::new(context));
    
//         self.execution_context
//             .write()
//             .await
//             .insert(execution_id.clone(), context);

//         (execution_id,cancellation_token)
//     }

//     fn CreateSequenceExecutionContext(&self,sequence_id:String)->SequenceExecutionContext{
//         SequenceExecutionContext {
//                 sequence_id,
//                 root_sequence: None,
//                 next_sequences: None,
//                 tester: None,
//             }
//     }
    
//     async fn HandleExecutionContext(self:&Arc<ExecutionManager>,execution_id :String){
//         let is_exe_ctx=self.execution_context
//             .read().await
//             .get(&execution_id)
//             .cloned();


//         if let Some(ctx) = is_exe_ctx {
//             let context = ctx.read().await.context.clone();
        
//             if let Some(context) = context {
//                 match context {
//                     ExecutionContextType::SequenceExecutionContext(mut sequence_execution_context) => {
//                         // Use sequence_context here
//                         self.HandleSequenceExecutionContext(&mut sequence_execution_context);
//                     }
//                 }
//             }
//         }else{
//             //retune error as the new ly createed context not found
//         }
        
//     }

//     async fn HandleSequenceExecutionContext(&self,sequence_execution_context:&mut SequenceExecutionContext) -> Result<(), Error> {
//         let db = self.db.lock().await;
    
//         let sequences = self.sequence_obj.get_sequence_chain(
//             &db,
//             &sequence_execution_context.sequence_id,
//         )?;

//         let root_seq=1;
        
//         for sequence in sequences {
            
//             let action_ids = sequence.actions.clone();
    
//             let actions = self.action_obj.get_actions(&db, action_ids)?;

//             let mut http_action_ids: Vec<String> = Vec::new();
//             let mut ws_action_ids: Vec<String> = Vec::new();
            
//             for action in actions {
//                 if action.action_type == "http" {
//                     http_action_ids.push(action.action_id);
//                 } else {
//                     ws_action_ids.push(action.action_id);
//                 }
//             }

//             let http_actions = self.action_obj.get_http_actions(&db, http_action_ids)?;
            
//             let ws_actions = self.action_obj.get_ws_actions(&db, ws_action_ids)?;

//             let sequence_context=self.CreateSequenceContext(sequence, http_actions, ws_actions);
    
//             // Process the retrieved actions here.
//         }
    
//         Ok(())
//     }

//     fn CreateSequenceContext(&self,sequence: Sequence::sequence::Sequence,
//         http_actions: Vec<Action::HttpAction::HttpAction>,
//         ws_actions: Vec<Action::WsAction::WSAction>,
//     ) -> SequenceContext {
//         let sub_sequences: Vec<SubSequenceContext> = sequence
//             .sub_sequences
//             .into_values()
//             .map(|sub_sequence| {
//                 self.CreateSubSequenceContext(
//                     sub_sequence,
//                     &http_actions,
//                     &ws_actions,
//                 )
//             })
//             .collect();
    
//         let total_subsequnce = sub_sequences.len() as u64;
    
//         SequenceContext {
//             sequence_id: sequence.sequence_id,
//             sequence_name: sequence.sequence_name,
//             sub_sequences,
//             total_subsequnce,
//             sub_completed: 0,
//             cancellation_token: CancellationToken::new(),
//             completed: false,
//         }
//     }
    
//     fn CreateSubSequenceContext(&self,sub_sequence: Sequence::sequence::SubSequence,
//         http_actions: &[Action::HttpAction::HttpAction],
//         ws_actions: &[Action::WsAction::WSAction],
//     ) -> SubSequenceContext {
//         let mut action_context = HashMap::new();
    
//         for action_id in &sub_sequence.actions {
//             if http_actions.iter().any(|a| a.action_id == *action_id) {
//                 action_context.insert(
//                     action_id.clone(),
//                     self.CreateActionContext(action_id.clone(), "http"),
//                 );
//             } else if ws_actions.iter().any(|a| a.action_id == *action_id) {
//                 action_context.insert(
//                     action_id.clone(),
//                     self.CreateActionContext(action_id.clone(), "ws"),
//                 );
//             }
//         }
    
//         let total_actions = action_context.len() as u64;
    
//         SubSequenceContext {
//             action_context,
//             total_actions,
//             actions_completed: 0,
//             cancellation_token: CancellationToken::new(),
//         }
//     }
    
//     fn CreateActionContext(&self,action_id: String,action_type: &str,) -> ActionContext {
//         ActionContext {
//             req_context_id: uuid::Uuid::new_v4().to_string(),
//             action_id,
//             action_type: action_type.to_string(),
//             cancellation_token: CancellationToken::new(),
//         }
//     }

//     fn ProvideTester(sequences_context:&mut Vec<SequenceExecutionContext>){
        
//     }
// }



// struct ExecutionContext{
//     execution_id:String,
//     app_id:String,
//     cancellation_token: tokio_util::sync::CancellationToken,
//     context_type:String,
//     context:Option<ExecutionContextType>,
// }

// #[derive(Clone)]
// enum ExecutionContextType{
//     SequenceExecutionContext(SequenceExecutionContext)
// }


// #[derive(Clone)]
// struct SequenceExecutionContext{
//     sequence_id:String,
//     root_sequence:Option<SequenceContext>,
//     next_sequences:Option<Vec<SequenceContext>>,
//     tester:Option<Tester>
// }

// #[derive(Clone)]
// pub struct Tester {  
//     pub tester_id:String,
//     pub client: reqwest::Client,
//     pub sequence_state: Arc<TokioRWLock<SequenceState>>,
//     pub websocket_manager: Arc<TokioRWLock<HashMap<String, Arc<TokioRWLock<WsConnection>>>>>,
// }

// #[derive(Clone)]
// struct SequenceContext{
//     sequence_id:String,
//     sequence_name:String,
//     sub_sequences:Vec<SubSequenceContext>,
//     total_subsequnce:u64,
//     sub_completed:u64,
//     cancellation_token: tokio_util::sync::CancellationToken,
//     completed:bool,
// }

// #[derive(Clone)]
// struct SubSequenceContext {
//     action_context: HashMap<String, ActionContext>,
//     total_actions:u64,
//     actions_completed:u64,
//     pub cancellation_token: tokio_util::sync::CancellationToken,

// }

// #[derive(Clone)]
// struct ActionContext {
//     pub req_context_id: String,
//     pub action_id: String,
//     pub action_type: String,
//     pub cancellation_token: tokio_util::sync::CancellationToken,
// }



// struct AppTesterContext{
//     app_id:String,
//     mode:String,
//     tester_id:String
// }

// struct TesterProvider{
//     app_context:HashMap<String,AppTesterContext>,
//     tester:HashMap<String,Tester>
// }

// impl TesterProvider{

//     async fn CreateAppTesterContext(&self, app_id: String, tester_id: String) {
//         let tester_context = AppTesterContext {
//             app_id: app_id.clone(),
//             mode: "default".to_string(),
//             tester_id,
//         };

//         self.app_context.insert(app_id, tester_context);
//     }

//     async fn CreateTester(&self, tester_id: String) {
//         let tester = Tester {
//             tester_id: tester_id.clone(),
//             client: reqwest::Client::new(),
//             sequence_state: Arc::new(TokioRWLock::new(SequenceState::new())),
//             websocket_manager: Arc::new(TokioRWLock::new(HashMap::new())),
//         };

//         self.tester.insert(tester_id, tester);
//     }

    
// }
