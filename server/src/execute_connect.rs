use std::sync::{Arc, Mutex};

use structs::connect::Connect;
use structs::connack::Connack;
use crate::client_session::{ClientSession, Subscription};
use crate::context::Context;

pub fn execute_connect(context: Arc<Mutex<Context>>, connect: &Connect, client_session: &mut ClientSession) {

    if client_session.connected {
        // The client already sent a CONNECT packet
        client_session.disconnect();
        return;
    }
    client_session.connected = true;

    let client_id = &connect.client_id;
    
    let mut mutex = context.as_ref().lock().ok().unwrap();
    let option_session = mutex.get_from_session_map(&client_id);
    
    let mut session_present = false;
    if let Some(old_session) = option_session {
        // TODO Si el flag correspondiente esta presente:
        // Copiar la info de la vieja sesion en la nueva
        session_present = true;
        for subscription in &old_session.subscriptions {
            client_session.subscriptions.push(Subscription { topic: subscription.topic.to_owned(), qos: subscription.qos });   
        }
        old_session.disconnect();
    }
    
    /*  THIS FAIL
    mutex.add_to_session_map(client_id.to_string(), ClientSession {
         tcp_stream: client_session.tcp_stream, connected: client_session.connected, subscriptions: client_session.subscriptions 
    });
    */

    let connack = Connack{
        session_present,
        return_code: 0
    };

    connack.write_to(&mut client_session.tcp_stream).ok();
}