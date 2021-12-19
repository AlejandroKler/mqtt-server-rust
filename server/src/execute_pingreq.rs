use crate::client_session::ClientSession;
use std::io::Write;
use structs::pingreq::Pingreq;
use structs::pingresp::Pingresp;
use tracing::info;

/// Given a Pingreq and a ClientSession, this will respond with the Pingresp package.

pub fn execute_pingreq(
    _connect: &Pingreq,
    client_session: &mut ClientSession,
) -> std::io::Result<()> {
    let byte = (208_u8).to_be_bytes(); // 128
    client_session
        .tcp_stream
        .write_all(&byte)
        .expect("Error when tried to send message.");
    let pingresp = Pingresp {};

    info!(
        "Sending {:?} to client {}",
        pingresp, client_session.client_id
    );
    pingresp.write_to(&mut client_session.tcp_stream).ok();
    Ok(())
}
