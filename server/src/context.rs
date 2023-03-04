use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};
use std::collections::hash_map::Iter;

use crate::client_session::ClientSession;
use crate::session_store::SessionStore;

/// Contains server context and an authentication map with authenticated clients.

#[derive(Debug)]
pub struct Context {
    session_map: HashMap<String, Arc<Mutex<ClientSession>>>,
    authentication_map: HashMap<String, String>,
    session_store: SessionStore,
}

impl Context {
    pub fn new(authentication_map: HashMap<String, String>) -> Self {
        let mut session_map = HashMap::new();
        let mut session_store = SessionStore::new();
        for session in session_store.get_all() {
            let client_session = ClientSession::create_from_persisted_session(&session);
            session_map.insert(
                client_session.client_id().to_string(),
                Arc::new(Mutex::new(client_session)),
            );
        }
        Self {
            session_map,
            authentication_map,
            session_store,
        }
    }

    pub fn add_to_session_map(
        &mut self,
        client_id: String,
        client_session: Arc<Mutex<ClientSession>>,
    ) {
        self.session_store
            .save(&client_session.lock().unwrap().to_persisted_session());
        self.session_map.insert(client_id, client_session);
    }

    pub fn get_from_session_map(
        &mut self,
        client_id: &str,
    ) -> Option<&Arc<Mutex<ClientSession>>> {
        self.session_map.get(client_id)
    }

    pub fn delete_from_session_map(
        &mut self,
        client_id: &str,
    ) -> Option<Arc<Mutex<ClientSession>>> {
        self.session_store.remove(client_id.to_string());
        self.session_map.remove(client_id)
    }

    pub fn update_session(&mut self, client_session: &ClientSession) {
        self.session_store
            .remove(client_session.client_id().to_string());
        self.session_store
            .save(&client_session.to_persisted_session());
    }

    pub fn authentication_map(&self) -> &HashMap<String, String> {
        &self.authentication_map
    }
    pub fn session_map(&self) -> Iter<'_, String, Arc<Mutex<ClientSession>>> {
        self.session_map.iter()
    }
}
