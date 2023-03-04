use std::sync::{Arc, Mutex};
use structs::puback::Puback;

use crate::client_session::ClientSession;
use crate::message_store::MessageStore;

pub fn execute_puback(
    message_store: Arc<Mutex<MessageStore>>,
    puback: &Puback,
    client_session: &mut ClientSession,
) -> std::io::Result<()> {
    message_store
        .as_ref()
        .lock()
        .ok()
        .unwrap()
        .mark_as_acknowledged(client_session.client_id().to_string(), puback);

    Ok(())
}
