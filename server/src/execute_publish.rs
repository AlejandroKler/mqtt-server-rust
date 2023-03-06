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

pub fn execute_publish(
    context: Arc<Mutex<Context>>,
    message_store: Arc<Mutex<MessageStore>>,
    retained_message_store: Arc<Mutex<MessageStore>>,
    publish: &Publish,
    client_session: &mut ClientSession,
) -> std::io::Result<()> {
    send_new_publish_to_subscribers(
        context,
        message_store,
        retained_message_store,
        publish,
        client_session,
    );

    if publish.qos == 1 {
        send_puback(publish, client_session);
    }
    Ok(())
}

fn send_new_publish_to_subscribers(
    context: Arc<Mutex<Context>>,
    message_store: Arc<Mutex<MessageStore>>,
    retained_message_store: Arc<Mutex<MessageStore>>,
    publish: &Publish,
    client_session: &mut ClientSession,
) {
    let mutex = context.as_ref().lock().ok().unwrap();
    for (client_id, arc_other_client_session) in mutex.session_map() {
        if *client_id == client_session.client_id() {
            iterate_subscriptions_and_send(
                message_store.clone(),
                retained_message_store.clone(),
                client_session,
                publish,
            );
        } else {
            let mut lock = arc_other_client_session.lock();
            let other_client_session = lock.as_deref_mut().unwrap();
            iterate_subscriptions_and_send(
                message_store.clone(),
                retained_message_store.clone(),
                other_client_session,
                publish,
            );
        }
    }
    drop(mutex);
}

fn iterate_subscriptions_and_send(
    message_store: Arc<Mutex<MessageStore>>,
    retained_message_store: Arc<Mutex<MessageStore>>,
    client_session: &mut ClientSession,
    original_publish: &Publish,
) {
    if !client_session.connected && original_publish.qos == 0 {
        return;
    }
    if original_publish.retain_flag {
        let mut rms = retained_message_store.as_ref().lock().ok().unwrap();
        rms.save_retained_message(original_publish);
    }
    let original_topic = original_publish.topic_name.clone();
    for s in client_session.get_subscriptions() {
        if topic_match(&s.topic, &original_topic) {
            let new_publish = generate_publish(original_publish);
            if original_publish.qos > 0 {
                let mut ms = message_store.as_ref().lock().ok().unwrap();
                ms.save_publish_before_send(client_session.client_id().to_string(), &new_publish);
            }
            if client_session.connected {
                new_publish.write_to(client_session.stream.write()).ok();
            }
            break; // Only dispatch one message per client.
        }
    }
}

pub fn generate_publish(original_publish: &Publish) -> Publish {
    let mut msb = 0;
    let mut lsb = 0;
    if original_publish.qos > 0 {
        (msb, lsb) = create_packet_identifier();
    }
    Publish {
        dup_flag: false, // This is the first time this message is sent.
        qos: original_publish.qos,
        retain_flag: original_publish.retain_flag,
        topic_name: original_publish.topic_name.clone(),
        packet_identifier_msb: msb,
        packet_identifier_lsb: lsb,
        payload: original_publish.payload.clone(),
    }
}

pub fn send_puback(publish: &Publish, client_session: &mut ClientSession) {
    let puback = Puback {
        packet_identifier_msb: publish.packet_identifier_msb,
        packet_identifier_lsb: publish.packet_identifier_lsb,
    };
    info!(
        "Sending {:?} to client {}",
        puback,
        client_session.client_id()
    );
    puback.write_to(client_session.stream.write()).ok();
}
