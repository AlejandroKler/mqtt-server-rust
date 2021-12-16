use std::net::Shutdown;
use std::sync::{Arc, Mutex};
use crate::client_session::ClientSession;
use crate::context::Context;

pub fn execute_disconnect(_context: Arc<Mutex<Context>>, client_session: &mut ClientSession) {
    client_session.connected = false;
    client_session.tcp_stream.shutdown(Shutdown::Both).unwrap();
}