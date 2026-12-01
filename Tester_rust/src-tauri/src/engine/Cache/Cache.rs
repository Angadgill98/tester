use std::time::Duration;
use moka::sync::Cache;

use crate::engine::{
    Action::{
        HttpAction::HttpAction,
        WsAction::WSAction,
        action::Action,
    },
    Application::applciation::Application, Sequence::sequence::Sequence,
};

use std::sync::{Arc, LazyLock};
use tokio::sync::RwLock;

pub static GLOBAL_CACHE: LazyLock<Arc<RwLock<GloabalCache>>> =
LazyLock::new(|| {
    Arc::new(RwLock::new(GloabalCache::new()))
});

pub struct GloabalCache {
    pub sequences: Cache<String, Sequence>,
    pub applications: Cache<String, Application>,
    pub actions: Cache<String, Action>,
    pub http_actions: Cache<String, HttpAction>,
    pub ws_actions: Cache<String, WSAction>,
}

impl GloabalCache {
    pub fn new() -> Self {
        Self {
            sequences: Cache::builder()
                .time_to_idle(Duration::from_secs(90))
                .build(),
            applications: Cache::builder()
                .time_to_idle(Duration::from_secs(90))
                .build(),

            actions: Cache::builder()
                .time_to_idle(Duration::from_secs(90))
                .build(),

            http_actions: Cache::builder()
                .time_to_idle(Duration::from_secs(90))
                .build(),

            ws_actions: Cache::builder()
                .time_to_idle(Duration::from_secs(90))
                .build(),
        }
    }

    // Sequences
    pub fn add_sequence(&self, id: String, data: Sequence) {
        self.sequences.insert(id, data);
    }
    
    pub fn update_sequence(&self, id: String, data: Sequence) {
        self.sequences.insert(id, data);
    }
    
    pub fn delete_sequence(&self, id: &str) {
        self.sequences.invalidate(id);
    }
    
    pub fn get_sequence(&self, id: &str) -> Option<Sequence> {
        self.sequences.get(id)
    }
    
    // Applications
    pub fn add_application(&self, id: String, data: Application) {
        self.applications.insert(id, data);
    }

    pub fn update_application(&self, id: String, data: Application) {
        self.applications.insert(id, data);
    }

    pub fn delete_application(&self, id: &str) {
        self.applications.invalidate(id);
    }

    // Actions
    pub fn add_action(&self, id: String, data: Action) {
        self.actions.insert(id, data);
    }

    pub fn update_action(&self, id: String, data: Action) {
        self.actions.insert(id, data);
    }

    pub fn delete_action(&self, id: &str) {
        self.actions.invalidate(id);
    }

    // HTTP Actions
    pub fn add_http_action(&self, id: String, data: HttpAction) {
        self.http_actions.insert(id, data);
    }

    pub fn update_http_action(&self, id: String, data: HttpAction) {
        self.http_actions.insert(id, data);
    }

    pub fn delete_http_action(&self, id: &str) {
        self.http_actions.invalidate(id);
    }

    // WebSocket Actions
    pub fn add_ws_action(&self, id: String, data: WSAction) {
        self.ws_actions.insert(id, data);
    }

    pub fn update_ws_action(&self, id: String, data: WSAction) {
        self.ws_actions.insert(id, data);
    }

    pub fn delete_ws_action(&self, id: &str) {
        self.ws_actions.invalidate(id);
    }

    // Applications
    pub fn get_application(&self, id: &str) -> Option<Application> {
        self.applications.get(id)
    }
    
    // Actions
    pub fn get_action(&self, id: &str) -> Option<Action> {
        self.actions.get(id)
    }
    
    // HTTP Actions
    pub fn get_http_action(&self, id: &str) -> Option<HttpAction> {
        self.http_actions.get(id)
    }
    
    // WebSocket Actions
    pub fn get_ws_action(&self, id: &str) -> Option<WSAction> {
        self.ws_actions.get(id)
    }
}
