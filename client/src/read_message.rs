use structs::{connack::Connack, fixed_header::FixedHeader, packet_type::{CONNACK_PACKET_TYPE, PUBLISH_PACKET_TYPE, PUBACK_PACKET_TYPE, SUBACK_PACKET_TYPE}, publish::Publish};
use structs::puback::Puback;
use structs::suback::Suback;

use crate::server_client::ServerSession;

pub fn read_messages(server_session: &mut ServerSession) -> std::io::Result<()> {
    loop {
        if read_one_message(server_session).is_err() {
            println!("Fin lectura de stream");
            break;
        }
    }
    Ok(())
}

pub fn read_one_message(server_session: &mut ServerSession) -> std::io::Result<()> {

    let fixed_header = FixedHeader::read_from(server_session.tcp_stream)
        .expect("To do handle error");

    match fixed_header.packet_type {
        CONNACK_PACKET_TYPE => handle_connack(server_session, &fixed_header),
        PUBACK_PACKET_TYPE => handle_puback(server_session),
        PUBLISH_PACKET_TYPE => handle_publish(server_session, &fixed_header),
        SUBACK_PACKET_TYPE => handle_suback(server_session, &fixed_header),
        _ => {println!("No encontre el mensaje")}
    }
    Ok(())
}

fn handle_connack(server_session: &mut ServerSession, _fixed_header: &FixedHeader) {
    let packet = Connack::read_from(server_session.tcp_stream).unwrap();
    println!("Recibió {:?}", packet);
}


fn handle_publish(server_session: &mut ServerSession, fixed_header: &FixedHeader) {
    let packet = Publish::read_from(server_session.tcp_stream, fixed_header).unwrap();
    println!("Recibió {:?}", packet);
}

fn handle_puback(server_session: &mut ServerSession) {
    let packet = Puback::read_from(server_session.tcp_stream).unwrap();
    println!("Recibió {:?}", packet);
}

fn handle_suback(server_session: &mut ServerSession, fixed_header: &FixedHeader) {
    let packet = Suback::read_from(server_session.tcp_stream, fixed_header).unwrap();
    println!("Recibió {:?}", packet);
}