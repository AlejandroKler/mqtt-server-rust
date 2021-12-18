use std::error;
use std::sync::{Arc, Mutex};
use crate::client_session::ClientSession;
use crate::context::Context;
use crate::errors::ShouldDisconnect;

pub fn execute_disconnect(_context: Arc<Mutex<Context>>, _client_session: &mut ClientSession) -> std::result::Result<(), Box<dyn error::Error>> {
    Err(Box::new(ShouldDisconnect {}))
}