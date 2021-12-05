use std::net::TcpStream;
use std::sync::{Arc, Mutex};

use structs::connect::Connect;
use structs::connack::Connack;
use crate::client_session::{ClientSession};
use crate::context::Context;

pub fn execute_connect(context: Arc<Mutex<Context>>, connect: &Connect, tcp_stream : TcpStream) -> Arc<Mutex<ClientSession>> {

    let client_id = &connect.client_id;
    
    let mut mutex = context.as_ref().lock().ok().unwrap();
    let option_session = mutex.get_from_session_map(&client_id);
    
    let new_client_session;
    let mut session_present = false;
    if let Some(old_session) = option_session {
        // TODO Si el flag correspondiente esta presente (quizas no siempre queramos reusar la sesion)

        new_client_session = ClientSession::restore_session(old_session.clone(), tcp_stream);
        session_present = true;
    } else {
        new_client_session = ClientSession::create(tcp_stream);
    }
    
    let arc = Arc::new(Mutex::new(new_client_session));
    mutex.add_to_session_map(client_id.to_string(), arc.clone()); // Move value to map

    let connack = Connack{
        session_present,
        return_code: 0
    };

    let client_session = arc.clone();
    let mut mutex = client_session.as_ref().lock().ok().unwrap();
    connack.write_to(&mut mutex.tcp_stream).ok();
    
    return arc;
}