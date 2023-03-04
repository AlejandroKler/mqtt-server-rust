use crate::client_session::ClientSession;
use crate::errors::ShouldDeleteSession;
use crate::message_store::MessageStore;
use std::error;
use std::sync::{Arc, Mutex};

/// Given a context and a ClientSession, this will close the connection with users tcp stream
/// and leave the clients state in disconnected

pub fn execute_disconnect(
    message_store: Arc<Mutex<MessageStore>>,
    client_session: &mut ClientSession,
) -> Result<(), Box<dyn error::Error>> {
    let mut mutex = message_store.as_ref().lock().unwrap();
    mutex.remove_messages(client_session.client_id().to_string());

    Err(Box::new(ShouldDeleteSession {}))
}
