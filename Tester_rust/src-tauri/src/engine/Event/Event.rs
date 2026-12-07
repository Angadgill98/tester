use std::{collections::HashMap, sync::{Arc, LazyLock}};


use serde::Serialize;
use serde_json::Value;

type TokioRWLock<T> = tokio::sync::RwLock<T>;


pub static EVENT_MANAGER: LazyLock<Arc<TokioRWLock<EventManager>>> =
    LazyLock::new(|| {
        Arc::new(TokioRWLock::new(EventManager {
            event_collector: HashMap::new(),
        }))
    });
pub struct EventManager{
    pub event_collector:HashMap<String,Arc<TokioRWLock<EventCollector>>>
}

impl EventManager {
    pub fn create_event_collector(&mut self, collector_key: String) -> tokio::sync::mpsc::Sender<Event> {
        let collector = EventCollector::new(collector_key.clone());
    
        let sender = collector.sender.clone();
    
        let collector = Arc::new(TokioRWLock::new(collector));
    
        let collector_clone = Arc::clone(&collector);
    
        tokio::spawn(async move {
            loop {
                let mut guard = collector_clone.write().await;
    
                match guard.receiver.recv().await {
                    Some(event) => {
                        guard.events.push(event);
                    }
                    None => break,
                }
            }
        });
    
        self.event_collector.insert(
            collector_key,
            collector,
        );
    
        sender
    }

    pub fn create_event<T: Serialize>(message:String,data: T,event_key:String) -> Event {
        Event::new(message, data, event_key)
    }
}

struct EventCollector {
    collector_key:String, 
    receiver: tokio::sync::mpsc::Receiver<Event>,
    sender:tokio::sync::mpsc::Sender<Event>,
    events:Vec<Event>
}

impl EventCollector {
    pub fn new(collector_key: String) -> Self {
        let (sender, receiver) =
            tokio::sync::mpsc::channel::<Event>(100);

        Self {
            collector_key,
            sender,
            receiver,
            events: Vec::new(),
        }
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