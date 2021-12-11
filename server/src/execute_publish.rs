use std::sync::{Mutex, Arc};
use structs::puback::Puback;

use structs::publish::Publish;

use crate::{client_session::ClientSession, context::Context};


pub fn execute_publish(context: Arc<Mutex<Context>>, publish: &Publish, client_session: &mut ClientSession) {
    let topic = publish.topic_name.clone();

    let mutex = context.as_ref().lock().ok().unwrap();
    let message = Publish {
        dup_flag: false, qos: 0,
        retain_flag: false,
        topic_name: topic.clone(),
        payload: publish.payload.clone(),
        packet_identifier_msb: 0,
        packet_identifier_lsb: 10
    };

    for (client_id, arc_other_client_session) in &mutex.session_map {
        if *client_id == client_session.client_id {
            iterate_subscriptions_and_send(client_session, topic.clone(), &message);
        } else {
            let mut lock = arc_other_client_session.lock();
            let other_client_session = lock.as_deref_mut().unwrap();
            iterate_subscriptions_and_send(other_client_session, topic.clone(), &message);
        }
    }

    let puback = Puback {
        packet_identifier_msb: publish.packet_identifier_msb,
        packet_identifier_lsb: publish.packet_identifier_lsb
    };

    // Send puback response
    puback.write_to(&mut client_session.tcp_stream).ok();

}

fn iterate_subscriptions_and_send(client_session: &mut ClientSession, topic: String, message: &Publish) {
    if !client_session.connected {
        return;
    }
    for s in &client_session.subscriptions {
        if topic_match(&topic, &s.topic) {
            message.write_to(&mut client_session.tcp_stream).ok();
            break; // Only dispatch one message per client.
        }
    }
}

fn topic_match(topic_name: &String, topic_regex: &String) -> bool {
    return *topic_name == *topic_regex;
}