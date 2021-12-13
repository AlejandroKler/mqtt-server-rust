use std::{collections::HashMap, sync::{Arc, Mutex}};

use crate::client_session::ClientSession;

#[derive(Debug)]
pub struct Context {
    pub session_map : HashMap<String, Arc<Mutex<ClientSession>>>,
    pub authentication_map : HashMap<String, String>
}

impl Context {

    pub fn add_to_session_map(&mut self, session_id: String, client_session: Arc<Mutex<ClientSession>>) {
        self.session_map.insert(session_id, client_session);
    }

    pub fn get_from_session_map(&mut self, session_id: &String) -> Option<& mut Arc<Mutex<ClientSession>>> {
        return self.session_map.get_mut(session_id);
    }

    pub fn add_to_authentication_map(&mut self, username: String, password: String) {
        self.authentication_map.insert(username, password);
    }
}