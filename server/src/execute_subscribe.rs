use std::borrow::Borrow;
use std::sync::{Arc, Mutex};
use structs::suback::Suback;
use structs::subscribe::Subscribe;
use tracing::info;

use crate::client_session::{ClientSession, Subscription};
use crate::execute_publish::execute_publish;
use crate::MessageStore;

/// Given a Subscribe and a ClientSession, this will add to the user topics list the topic
/// to which they want to subscribe with its QoS and returning Puback for each topic.

pub fn execute_subscribe(
    subscribe: &Subscribe,
    client_session: &mut ClientSession,
    retained_message_store: Arc<Mutex<MessageStore>>,
) -> std::io::Result<()> {
    let mut result = Vec::new();

    for topic in &subscribe.payload {
        if is_valid_topic(topic.topic_filter.clone()) {
            let subscription = Subscription {
                topic: topic.topic_filter.clone(),
                qos: topic.qos,
            };
            client_session
                .subscriptions
                .push(subscription);
            result.push(topic.qos);

            send_retained_messages(client_session, retained_message_store.clone(), topic.topic_filter.clone());
        } else {
            result.push(0x80_u8);
        }
    }

    let suback = Suback {
        code: result,
        packet_identifier_msb: subscribe.packet_identifier_msb,
        packet_identifier_lsb: subscribe.packet_identifier_lsb,
    };

    info!(
        "Sending {:?} to client {}",
        suback, client_session.client_id
    );
    suback.write_to(&mut client_session.tcp_stream)?;

    Ok(())
}

fn send_retained_messages(client_session: &mut ClientSession, retained_message_store: Arc<Mutex<MessageStore>>, topic: String) {
    let mut retained_message_store_mutex = retained_message_store.as_ref().lock().ok().unwrap();
    let messages =
        &mut retained_message_store_mutex.get_unacknowledged_messages(topic);
    for m in messages {
        m.dup_flag = true;
        m.write_to(&mut client_session.tcp_stream).ok();
    }
}

fn is_valid_topic(topic: String) -> bool {
    let split_topic_name: Vec<&str> = topic.split('/').collect();
    let wrong_semantic = split_topic_name
        .iter()
        .any(|&string| (string.contains('#') || string.contains('+')) && string.len() >= 2);
    if topic.is_empty() || wrong_semantic {
        return false;
    }
    true
}
