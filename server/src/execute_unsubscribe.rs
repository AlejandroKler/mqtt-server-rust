use structs::unsuback::Unsuback;
use structs::unsubscribe::Unsubscribe;

use crate::client_session::ClientSession;

pub fn execute_unsubscribe(unsubscribe: &Unsubscribe, client_session: &mut ClientSession) {
    for topic in &unsubscribe.payload {
        client_session.subscriptions.retain(|subscription| subscription.topic == topic.topic_filter);
    }

    let unsuback = Unsuback {
        packet_identifier_msb: unsubscribe.packet_identifier_msb,
        packet_identifier_lsb: unsubscribe.packet_identifier_lsb
    };

    unsuback.write_to(&mut client_session.tcp_stream).ok();
}