use std::collections::HashMap;

use crate::client_session::ClientSession;

#[derive(Debug)]
pub struct Context<'a> {
    pub session_map : HashMap<String, ClientSession<'a>>
}

impl <'a> Context<'a> {

    pub fn add_to_session_map(&mut self, session_id: String, client_session: ClientSession<'a>) {
        self.session_map.insert(session_id, client_session);
    }

    pub fn get_from_session_map(&mut self, session_id: &String) -> Option<&'a mut ClientSession> {
        return self.session_map.get_mut(session_id);
    }
}