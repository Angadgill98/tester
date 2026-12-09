use std::{collections::HashMap, sync::{Arc, LazyLock}};


use serde::Serialize;
use serde_json::Value;
use tauri::Emitter;

type TokioRWLock<T> = tokio::sync::RwLock<T>;


pub static EVENT_MANAGER: LazyLock<Arc<TokioRWLock<EventManager>>> =
    LazyLock::new(|| {
        Arc::new(TokioRWLock::new(EventManager {
            event_collector: HashMap::new(),
            event_sender:HashMap::new()
        }))
    });
    
pub struct EventManager{
    event_collector:HashMap<String,Arc<TokioRWLock<EventCollector>>>,
    event_sender: HashMap<String, tokio::sync::mpsc::Sender<Event>>,
}

impl EventManager {
    pub fn create_event_collector(&mut self, collector_key: String) {
        let (collector,sender,mut receiver) = EventCollector::new(collector_key.clone());
        
        let collector = Arc::new(TokioRWLock::new(collector));
    
        let collector_clone = Arc::clone(&collector);
    
        tokio::spawn(async move {
            loop {
                let collector=Arc::clone(&collector_clone);
                match receiver.recv().await {
                    Some(event) => {
                        collector.write().await.handle_event(event);
                    },
                    None => break,
                }
            }
        });
    
        self.event_sender.insert(collector_key.clone(), sender);
        self.event_collector.insert(collector_key, collector);
    }
   
    pub fn create_event<T: Serialize>(&self,message:String,data: T,event_type:String) -> Event {
        Event::new(message, data, event_type)
    }

    pub async fn send_event(&self,collector_key: String,event:Event){
        let sender=self.get_sender(collector_key).await.unwrap();

        
        sender.send(event);
    } 

    async fn get_sender(&self,collector_key:String)-> Option<tokio::sync::mpsc::Sender<Event>> {
        self.event_sender.get(&collector_key).cloned()
    }
}

struct EventCollector {
    collector_key:String, 
    // receiver: tokio::sync::mpsc::Receiver<Event>,
    // sender:tokio::sync::mpsc::Sender<Event>,//moved in the manger itself
    events:HashMap<String,Vec<Event>>//msg ket and hte vent 
}

impl EventCollector {
    pub fn new(collector_key: String) -> (Self, tokio::sync::mpsc::Sender<Event>,tokio::sync::mpsc::Receiver<Event>,) {
        let (sender, receiver) = tokio::sync::mpsc::channel::<Event>(100);
    
        let collector = Self {
            collector_key,
            // receiver,
            events: HashMap::new(),
        };

        
        
        (collector, sender,receiver)
    }

    fn handle_event(&mut self,mut event:Event){
        match EventCollector::send_event(&mut event) {
            true => {
                // Event emitted successfully
                
            }
            false => {
                // Event emission failed; error is already saved in event.error
            }
        };
        self.events
            .entry(event.event_type.clone())
            .or_default()
            .push(event);
    }

    pub fn send_event(event: &mut Event) -> bool {
        let app = crate::GET_APP_HANDLE();
    
        app.emit(event.event_type.as_str(), event.data.clone())
            .map(|_| true)
            .unwrap_or_else(|error| {
                event.error = Some(error.to_string());
                eprintln!("Failed to emit event: {}", error);
                false
            })
    }
}

#[derive(Clone, Serialize)]
struct Event{
    event_type:String,
    message:String,
    data:Value,
    error:Option<String>
}

impl Event {
    fn new<T: Serialize>(message:String,data: T,event_type:String) -> Event {
        
        let data: Value = serde_json::to_value(data).unwrap();
        

        let event = Event {
            event_type,
            message,
            data,
            error:None
        };

        

        event
    }

    fn clear_data<T>(data: T){//to remove those strcut which dosent implment hte serialize like cancellationtoken ,arc,tokiorwlock
        
    }
}