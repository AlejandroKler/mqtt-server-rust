use structs::{connack::Connack, fixed_header::FixedHeader, packet_type::CONNACK_PACKET_TYPE};

use crate::server_client::ServerSession;


pub fn read_message(server_session: &mut ServerSession) -> std::io::Result<()> {

    let fixed_header = FixedHeader::read_from(server_session.tcp_stream)
        .expect("To do handle error");

    match fixed_header.packet_type {
        CONNACK_PACKET_TYPE => handle_connack(server_session, &fixed_header),
        _ => {}
    }
    Ok(())
}

fn handle_connack(server_session: &mut ServerSession, _fixed_header: &FixedHeader) {
    let packet = Connack::read_from(server_session.tcp_stream).unwrap();
    println!("Recibió {:?}", packet);
    //execute_connack(&packet, client_session);
}
