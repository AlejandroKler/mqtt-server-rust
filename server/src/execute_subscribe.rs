use structs::suback::Suback;
use structs::subscribe::Subscribe;

use crate::client_session::ClientSession;



pub fn execute_subscribe(subscribe: &Subscribe, client_session: &mut ClientSession) -> std::io::Result<()> {
    let mut result = Vec::new();

    for topic in &subscribe.payload {
        if is_valid_topic(topic.topic_filter.clone()) {
            client_session.subscriptions.push(crate::client_session::Subscription {
                topic: topic.topic_filter.clone(),
                qos: topic.qos,
            });
            result.push(topic.qos.clone());
        } else {
            result.push(0x80 as u8);
        }
    }

    let suback = Suback {
        code: result,
        packet_identifier_msb: subscribe.packet_identifier_msb,
        packet_identifier_lsb: subscribe.packet_identifier_lsb
    };

    suback.write_to(&mut client_session.tcp_stream)?;

    Ok(())
}

fn is_valid_topic(topic: String) -> bool {
    let split_topic_name: Vec<&str> = topic.split("/").collect();
    let wrong_semantic = split_topic_name
        .iter()
        .any(|&string| (string.contains('#') || string.contains('+')) && string.len() >= 2);
    if topic.len() < 1 || wrong_semantic {
        return false;
    }
    return true;
}