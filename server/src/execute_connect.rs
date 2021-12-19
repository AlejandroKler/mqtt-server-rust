use std::net::TcpStream;
use std::sync::{Arc, Mutex, MutexGuard};

use crate::client_session::ClientSession;
use crate::context::Context;
use structs::connack::Connack;
use structs::connect::Connect;
use tracing::info;
use uuid::Uuid;

/// Given a context and a tcp stream, this will validate that the username and password of the
/// Connect packet are authenticated and if the protocol is met, Conack is returned.

pub fn execute_connect(
    context: Arc<Mutex<Context>>,
    connect: &Connect,
    tcp_stream: TcpStream,
) -> std::io::Result<Arc<Mutex<ClientSession>>> {
    let mut mutex = context.as_ref().lock().ok().unwrap();
    if mutex
        .authentication_map
        .contains_key(connect.username.as_ref().unwrap())
    {
        info!("The user is authenticated.");
        //TODO verificar contraseña (por qué es un vector de bytes?)
    } else {
        info!("The user is not authenticated.");
    }

    let mut client_id = connect.client_id.clone();
    let mut clean_session = connect.clean_session;
    if client_id.len() == 0 {
        clean_session = true;
        client_id = Uuid::new_v4().to_string();
    }

    let (new_client_session, session_present) =
        manage_session(&mut mutex, &client_id, clean_session, tcp_stream);

    // Update context map
    let arc = Arc::new(Mutex::new(new_client_session));
    mutex.add_to_session_map(client_id.to_string(), arc.clone());
    let arc_client_session = arc.clone();
    let mut client_session = arc_client_session.as_ref().lock().ok().unwrap();

    let mut connack = Connack {
        session_present,
        return_code: 0,
    };

    client_session.keep_alive = connect.keep_alive;
    client_session.will_retain = connect.will_retain;
    client_session.will_topic = connect.will_topic.clone();
    client_session.will_message = connect.will_message.clone();
    client_session.will_qos = connect.qos;

    // Validations
    if connect.protocol_level != 4 {
        connack.session_present = false;
        connack.return_code = 1; // unacceptable protocol level
    }
    if connect.client_id.len() == 0 && !connect.clean_session {
        connack.session_present = false;
        connack.return_code = 2; // identifier rejected
    }

    info!(
        "Sending {:?} to client {}",
        connack, client_session.client_id
    );
    connack.write_to(&mut client_session.tcp_stream).ok();

    return Ok(arc);
}

fn manage_session(
    mutex: &mut MutexGuard<Context>,
    client_id: &String,
    connect_clean_session: bool,
    tcp_stream: TcpStream,
) -> (ClientSession, bool) {
    let option_session = mutex.get_from_session_map(&client_id);

    let new_client_session;
    let mut session_present = false;
    if let Some(arc_old_session) = option_session {
        let locked_client_session = arc_old_session.lock();
        let old_session = locked_client_session.as_deref().unwrap();

        // We should not restore session if clean_session is set to 1
        if connect_clean_session || old_session.clean_session {
            new_client_session = ClientSession::create(tcp_stream, client_id.clone());
        } else {
            new_client_session =
                ClientSession::restore_session(old_session, tcp_stream, client_id.clone());
            session_present = true;
        }
        drop(locked_client_session);
    } else {
        new_client_session = ClientSession::create(tcp_stream, client_id.clone());
    }
    return (new_client_session, session_present);
}
