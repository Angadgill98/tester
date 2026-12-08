use std::{collections::HashMap, sync::{Arc, LazyLock}};


use serde::Serialize;
use serde_json::Value;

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
        let (collector,sender) = EventCollector::new(collector_key.clone());
        
        let collector = Arc::new(TokioRWLock::new(collector));
    
        let collector_clone = Arc::clone(&collector);
    
        tokio::spawn(async move {
            loop {
                let mut guard = collector_clone.write().await;
    
                match guard.receiver.recv().await {
                    Some(event) => guard.events.push(event),
                    None => break,
                }
            }
        });
    
        self.event_sender.insert(collector_key.clone(), sender);
        self.event_collector.insert(collector_key, collector);
    }
   
    pub fn create_event<T: Serialize>(message:String,data: T,event_key:String) -> Event {
        Event::new(message, data, event_key)
    }

    pub async fn get_sender(&self,collector_key:String)-> Option<tokio::sync::mpsc::Sender<Event>> {
        self.event_sender.get(&collector_key).cloned()
    }
}

struct EventCollector {
    collector_key:String, 
    receiver: tokio::sync::mpsc::Receiver<Event>,
    // sender:tokio::sync::mpsc::Sender<Event>,//moved in the manger itself
    events:Vec<Event>
}

impl EventCollector {
    pub fn new(collector_key: String) -> (Self, tokio::sync::mpsc::Sender<Event>) {
        let (sender, receiver) = tokio::sync::mpsc::channel::<Event>(100);
    
        let collector = Self {
            collector_key,
            receiver,
            events: Vec::new(),
        };
    
        (collector, sender)
    }
    
}


struct Event{
    event_id:String,
    event_key:String,
    message:String,
    data:Value
}

impl Event {
    fn new<T: Serialize>(message:String,data: T,event_key:String) -> Event {
        let event_id = uuid::Uuid::new_v4().to_string();

        let data: Value = serde_json::to_value(data).unwrap();

        let event = Event {
            event_key,
            event_id: event_id.clone(),
            message,
            data,
        };

        

        event
    }
}