use std::sync::{Arc, Mutex};
use structs::puback::Puback;
use tracing::info;

use structs::publish::Publish;
use structs::utils::create_packet_identifier;

use crate::message_store::MessageStore;
use crate::wildcard::topic_match;
use crate::{client_session::ClientSession, context::Context};

/// Given a context, a Publish and a ClientSession, all the users topics are iterated
/// to see if they coincide with the Publish topic, if it matches, the message is sent.
/// If the QoS is equal to 1 then it returns Puback

pub fn execute_last_will_publish(
    context: Arc<Mutex<Context>>,
    message_store: Arc<Mutex<MessageStore>>,
    client_session: &mut ClientSession,
) -> std::io::Result<()> {
    send_last_will_testament(context, message_store, client_session);

    Ok(())
}

fn send_last_will_testament(
    context: Arc<Mutex<Context>>,
    message_store: Arc<Mutex<MessageStore>>,
    client_session: &mut ClientSession,
) {
    let mutex = context.as_ref().lock().ok().unwrap();
    for (client_id, arc_other_client_session) in &mutex.session_map {
        if *client_id == client_session.client_id {
            continue;
        } else {
            let mut lock = arc_other_client_session.lock();
            let other_client_session = lock.as_deref_mut().unwrap();
            iterate_subscriptions_and_send(message_store.clone(), other_client_session, client_session);
        }
    }
    drop(mutex);
}

fn iterate_subscriptions_and_send(
    message_store: Arc<Mutex<MessageStore>>,
    other_client_session: &mut ClientSession,
    client_session: &mut ClientSession
) {
    let last_will_topic = client_session.will_topic.as_ref().clone();
    for s in &other_client_session.subscriptions {
        if topic_match(&s.topic, &last_will_topic.clone().unwrap()) {
            println!("Topic match");
            let new_publish = generate_last_will_publish(client_session);
            if client_session.will_qos > 0 {
                let mut ms = message_store.as_ref().lock().ok().unwrap();
                ms.save_publish_before_send(other_client_session.client_id.to_string(), &new_publish);
            }
            if client_session.connected {
                info!(
                    "Sending {:?} to client {}",
                    new_publish, other_client_session.client_id
                );
                new_publish.write_to(&mut other_client_session.tcp_stream).ok();
            }
            break; // Only dispatch one message per client.
        }
    }
}

fn generate_last_will_publish(client_session: &mut ClientSession) -> Publish {
    let mut msb = 0;
    let mut lsb = 0;
    if client_session.will_qos > 0 {
        (msb, lsb) = create_packet_identifier();
    }
    Publish {
        dup_flag: false, // This is the first time this message is sent.
        qos: client_session.will_qos,
        retain_flag: client_session.will_retain,
        topic_name: client_session.will_topic.as_ref().unwrap().clone(),
        packet_identifier_msb: msb,
        packet_identifier_lsb: lsb,
        payload: client_session.will_message.as_ref().unwrap().clone(),
    }
}

fn send_puback(publish: &Publish, client_session: &mut ClientSession) {
    let puback = Puback {
        packet_identifier_msb: publish.packet_identifier_msb,
        packet_identifier_lsb: publish.packet_identifier_lsb,
    };
    info!(
        "Sending {:?} to client {}",
        puback, client_session.client_id
    );
    puback.write_to(&mut client_session.tcp_stream).ok();
}
