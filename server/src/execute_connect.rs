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
    let a = context.as_ref();
    let b = a.lock();
    let c = b.ok();
    let mut d = c.unwrap();

    let option_session = d.get_from_session_map(&client_id);
    /*let mutex_guard = context.lock();

    let mut option_session = None;
    if let Ok(mut context) = mutex_guard  {
        option_session = context.get_from_session_map(&client_id.to_owned());
    }
*/
    //let option_session = mutex_guard.unwrap().get_from_session_map(client_id);
    
    let mut session_present = false;
    if option_session.is_some() {
        let old_session = option_session.unwrap();
        // TODO Si el flag correspondiente esta presente:
        // Copiar la info de la vieja sesion en la nueva
        session_present = true;
        for subscription in &old_session.subscriptions {
            client_session.subscriptions.push(Subscription { topic: subscription.topic.to_owned(), qos: subscription.qos });   
        }
        old_session.disconnect();
    }
    //drop(mutex_guard);

    let connack = Connack{
        session_present,
        return_code: 0
    };

    connack.write_to(&mut client_session.tcp_stream).ok();
}