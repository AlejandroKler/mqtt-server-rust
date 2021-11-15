use structs::connect::Connect;
use structs::connack::Connack;
use std::io::Write;
use crate::client_session::ClientSession;

pub fn execute_connect(_connect: &Connect, client_session: &mut ClientSession) {

    if client_session.connected {
        // The client already sent a CONNECT packet
        client_session.disconnect();
        return;
    }
    client_session.connected = true;

    let byte = (32_u8).to_be_bytes(); // 128
    client_session.tcp_stream.write_all(&byte).expect("Error when tried to send message.");
    let connack = Connack{
        session_present: false,
        return_code: 0
    };

    connack.write_to(client_session.tcp_stream).ok();
}