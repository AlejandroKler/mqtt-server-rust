use std::sync::{Arc, Mutex};
use structs::unsuback::Unsuback;
use structs::unsubscribe::Unsubscribe;
use tracing::info;

use crate::client_session::ClientSession;
use crate::context::Context;

/// Given an Unsubscribe and a ClientSession, this will remove the desired topic from
/// the user's topics list, returning Unsuback.

pub fn execute_unsubscribe(
    context: Arc<Mutex<Context>>,
    unsubscribe: &Unsubscribe,
    client_session: &mut ClientSession,
) -> std::io::Result<()> {
    for topic in &unsubscribe.payload {
        client_session.remove_subscription(context.clone(), topic.topic_filter.clone());
    }

    let unsuback = Unsuback {
        packet_identifier_msb: unsubscribe.packet_identifier_msb,
        packet_identifier_lsb: unsubscribe.packet_identifier_lsb,
    };

    info!(
        "Sending {:?} to client {}",
        unsuback,
        client_session.client_id()
    );
    unsuback.write_to(client_session.stream.write())?;

    Ok(())
}
