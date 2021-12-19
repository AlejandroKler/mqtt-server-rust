use std::net::Shutdown;
use std::sync::{Arc, Mutex};
use crate::client_session::ClientSession;
use crate::context::Context;

/// Given a context and a ClientSession, this will close the connection with users tcp stream
/// and leave the clients state in disconnected

pub fn execute_disconnect(_context: Arc<Mutex<Context>>, client_session: &mut ClientSession) {
    client_session.connected = false;
    client_session.tcp_stream.shutdown(Shutdown::Both).unwrap();
}