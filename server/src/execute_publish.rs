use std::sync::{Arc, Mutex};
use structs::puback::Puback;
use tracing::info;

use structs::publish::Publish;

use crate::wildcard::topic_match;
use crate::{client_session::ClientSession, context::Context};

/// Given a context, a Publish and a ClientSession, all the users topics are iterated
/// to see if they coincide with the Publish topic, if it matches, the message is sent.
/// If the QoS is equal to 1 then it returns Puback

pub fn execute_publish(
    context: Arc<Mutex<Context>>,
    publish: &Publish,
    client_session: &mut ClientSession,
) -> std::io::Result<()> {
    let topic = publish.topic_name.clone();

    let mut message = Publish {
        dup_flag: false, // This is the first time this message is sended.
        qos: publish.qos,
        retain_flag: publish.retain_flag,
        topic_name: topic.clone(),
        packet_identifier_msb: 0,
        packet_identifier_lsb: 0,
        payload: publish.payload.clone(),
    };

    let mutex = context.as_ref().lock().ok().unwrap();
    for (client_id, arc_other_client_session) in &mutex.session_map {
        if *client_id == client_session.client_id {
            iterate_subscriptions_and_send(client_session, topic.clone(), &mut message);
        } else {
            let mut lock = arc_other_client_session.lock();
            let other_client_session = lock.as_deref_mut().unwrap();
            iterate_subscriptions_and_send(other_client_session, topic.clone(), &mut message);
        }
    }
    drop(mutex);

    if publish.qos == 1 {
        let puback = Puback {
            packet_identifier_msb: publish.packet_identifier_msb,
            packet_identifier_lsb: publish.packet_identifier_lsb,
        };
        info!(
            "Sending {:?} to client {}",
            puback, client_session.client_id
        );
        puback.write_to(&mut client_session.tcp_stream)?;
    }
    Ok(())
}

fn iterate_subscriptions_and_send(
    client_session: &mut ClientSession,
    topic: String,
    message: &mut Publish,
) {
    if !client_session.connected {
        return;
    }
    for s in &client_session.subscriptions {
        if topic_match(&s.topic, &topic) {
            message.write_to(&mut client_session.tcp_stream).ok();
            break; // Only dispatch one message per client.
        }
    }
}
