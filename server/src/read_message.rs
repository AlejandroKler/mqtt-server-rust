use std::sync::{Arc, Mutex};

use structs::{connect::Connect, fixed_header::FixedHeader, packet_type::{CONNECT_PACKET_TYPE, PINGREQ_PACKET_TYPE, SUBSCRIBE_PACKET_TYPE, UNSUBSCRIBE_PACKET_TYPE}, pingreq::Pingreq, subscribe::Subscribe, unsubscribe::Unsubscribe};

use crate::{client_session::ClientSession, execute_connect::execute_connect, execute_pingreq::execute_pingreq, context::Context};


pub fn read_messages(context: Arc<Mutex<Context>>, client_session: &mut ClientSession) -> std::io::Result<()> {
    loop {
        if read_one_message(context.clone(), client_session).is_err() {
            break;
        }
    }
    Ok(())
}

fn read_one_message(context: Arc<Mutex<Context>>, client_session: &mut ClientSession) -> std::io::Result<()> {

    let fixed_header = FixedHeader::read_from(&mut client_session.tcp_stream)?;

    match fixed_header.packet_type {
        CONNECT_PACKET_TYPE => handle_connect(context, client_session, &fixed_header),
        SUBSCRIBE_PACKET_TYPE => handle_subscribe(client_session, &fixed_header),
        UNSUBSCRIBE_PACKET_TYPE => handle_unsubscribe(client_session, &fixed_header),
        PINGREQ_PACKET_TYPE => handle_pingreq(client_session, &fixed_header),
        _ => {}
    }
    Ok(())
}

fn handle_connect(context: Arc<Mutex<Context>>, client_session: &mut ClientSession, fixed_header: &FixedHeader) {
    let connect = Connect::read_from(&mut client_session.tcp_stream, fixed_header).unwrap();
    println!("Recibió connect {:?}", connect);
    execute_connect(context, &connect, client_session);
}

fn handle_pingreq(client_session: &mut ClientSession, _fixed_header: &FixedHeader) {
    let packet = Pingreq::read_from(&mut client_session.tcp_stream).unwrap();
    println!("Recibió pingreq {:?}", packet);
    execute_pingreq(&packet, client_session);
}

fn handle_subscribe(client_session: &mut ClientSession, _fixed_header: &FixedHeader) {
    let packet = Subscribe::read_from(&mut client_session.tcp_stream).unwrap();
    println!("Recibió subscribe {:?}", packet);
}

fn handle_unsubscribe(client_session: &mut ClientSession, _fixed_header: &FixedHeader) {
    let packet = Unsubscribe::read_from(&mut client_session.tcp_stream).unwrap();
    println!("Recibió unsubscribe {:?}", packet);
}