use std::{
    net::TcpStream,
    sync::{Arc, Mutex},
    time::Duration,
};

use structs::puback::Puback;
use structs::suback::Suback;
use structs::{
    connack::Connack,
    fixed_header::FixedHeader,
    packet_type::{
        CONN_ACK_PACKET_TYPE, PUB_ACK_PACKET_TYPE, PUBLISH_PACKET_TYPE, SUB_ACK_PACKET_TYPE, UNSUB_ACK_PACKET_TYPE
    },
    publish::Publish,
};
use structs::unsuback::Unsuback;

use tracing::info;

use crate::server_client::ServerSession;

pub fn read_messages(server_session: Arc<Mutex<ServerSession>>) -> std::io::Result<()> {
    loop {
        if there_are_messages(server_session.clone())
            && read_one_message(server_session.clone()).is_err()
        {
            println!("Fin lectura de stream");
            break;
        }
    }
    Ok(())
}

pub fn read_one_message(arc_server_session: Arc<Mutex<ServerSession>>) -> std::io::Result<()> {
    let mut server_session = arc_server_session.as_ref().lock().ok().unwrap();

    let fixed_header = FixedHeader::read_from(&mut server_session.tcp_stream)?;

    match fixed_header.packet_type {
        CONN_ACK_PACKET_TYPE => handle_connack(&mut server_session, &fixed_header),
        PUB_ACK_PACKET_TYPE => handle_puback(&mut server_session),
        PUBLISH_PACKET_TYPE => handle_publish(&mut server_session, &fixed_header),
        SUB_ACK_PACKET_TYPE => handle_suback(&mut server_session, &fixed_header),
        UNSUB_ACK_PACKET_TYPE => handle_unsuback(&mut server_session),
        _ => {
            println!("No encontre el mensaje");
            info!("No encontre el mensaje");
        }
    }
    Ok(())
}

fn there_are_messages(arc_server_session: Arc<Mutex<ServerSession>>) -> bool {
    let server_session = arc_server_session.as_ref().lock().ok().unwrap();
    there_are_messages_stream(&server_session.tcp_stream)
}

fn there_are_messages_stream(tcp_stream: &TcpStream) -> bool {
    tcp_stream
        .set_read_timeout(Some(Duration::new(0, 100)))
        .ok();
    let mut buf = [0u8; 1];
    let peek = tcp_stream.peek(&mut buf);
    if peek.is_err() {
        return false;
    }
    tcp_stream.set_read_timeout(None).ok();
    peek.unwrap() != 0
}

fn handle_connack(server_session: &mut ServerSession, _fixed_header: &FixedHeader) {
    let packet = Connack::read_from(&mut server_session.tcp_stream).unwrap();
    println!("Recibió {:?}", packet);
}

fn handle_publish(server_session: &mut ServerSession, fixed_header: &FixedHeader) {
    let packet = Publish::read_from(&mut server_session.tcp_stream, fixed_header).unwrap();
    println!("Recibió {:?}", packet);
    server_session.publish_sender.send(packet).expect("Error sending publish by channel");
}

fn handle_puback(server_session: &mut ServerSession) {
    let packet = Puback::read_from(&mut server_session.tcp_stream).unwrap();
    println!("Recibió {:?}", packet);
    server_session.puback_sender.send(packet).expect("Error sending puback by channel");
}

fn handle_suback(server_session: &mut ServerSession, fixed_header: &FixedHeader) {
    let packet = Suback::read_from(&mut server_session.tcp_stream, fixed_header).unwrap();
    println!("Recibió {:?}", packet);
}

fn handle_unsuback(server_session: &mut ServerSession) {
    let packet = Unsuback::read_from(&mut server_session.tcp_stream).unwrap();
    println!("Recibió {:?}", packet);
}
