use structs::unsuback::Unsuback;
use structs::unsubscribe::Unsubscribe;
use tracing::info;

use crate::client_session::ClientSession;

/// Given an Unsubscribe and a ClientSession, this will remove the desired topic from
/// the user's topics list, returning Unsuback.

pub fn execute_unsubscribe(
    unsubscribe: &Unsubscribe,
    client_session: &mut ClientSession,
) -> std::io::Result<()> {
    for topic in &unsubscribe.payload {
        if let Some(pos) = client_session
            .subscriptions
            .iter()
            .position(|subscription| subscription.topic == topic.topic_filter)
        {
            client_session.subscriptions.remove(pos);
        }
    }

    let unsuback = Unsuback {
        packet_identifier_msb: unsubscribe.packet_identifier_msb,
        packet_identifier_lsb: unsubscribe.packet_identifier_lsb,
    };

    info!(
        "Sending {:?} to client {}",
        unsuback, client_session.client_id
    );
    unsuback.write_to(&mut client_session.tcp_stream)?;

    Ok(())
}
