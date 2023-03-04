use crate::client_session::ClientSession;
use crate::context::Context;
use crate::errors::ShouldDeleteSession;
use std::error;
use std::sync::{Arc, Mutex};

/// Given a context and a ClientSession, this will close the connection with users tcp stream
/// and leave the clients state in disconnected

pub fn execute_disconnect(
    _context: Arc<Mutex<Context>>,
    _client_session: &mut ClientSession,
) -> Result<(), Box<dyn error::Error>> {
    Err(Box::new(ShouldDeleteSession {}))
}
