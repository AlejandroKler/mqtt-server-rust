use std::net::Shutdown;
use std::{
    error,
    net::TcpStream,
    sync::{Arc, Mutex},
    time::Duration,
};
use structs::disconnect::Disconnect;
use structs::{
    connect::Connect,
    fixed_header::FixedHeader,
    packet_type::{
        CONNECT_PACKET_TYPE, DISCONNECT_PACKET_TYPE, PINGREQ_PACKET_TYPE, PUBLISH_PACKET_TYPE,
        SUBSCRIBE_PACKET_TYPE, UNSUBSCRIBE_PACKET_TYPE,
    },
    pingreq::Pingreq,
    publish::Publish,
    subscribe::Subscribe,
    unsubscribe::Unsubscribe,
};
use tracing::info;

use crate::execute_disconnect::execute_disconnect;
use crate::execute_unsubscribe::execute_unsubscribe;
use crate::{
    client_session::ClientSession, context::Context, execute_connect::execute_connect,
    execute_pingreq::execute_pingreq, execute_publish::execute_publish,
    execute_subscribe::execute_subscribe,
};

/// Read, if it exists, a message from the customer

pub fn read_messages(
    context: Arc<Mutex<Context>>,
    client_session: Arc<Mutex<ClientSession>>,
) -> std::io::Result<()> {
    loop {
        if there_are_messages(client_session.clone()) {
            match read_one_message(context.clone(), client_session.clone()) {
                Ok(_) => continue,
                Err(_) => {
                    // TODO chequear si el error es de ShouldDisconnect
                    let mut lock = client_session.lock();
                    let session = lock.as_deref_mut().ok().unwrap();
                    session.connected = false;
                    session.tcp_stream.shutdown(Shutdown::Both).unwrap();
                    info!("Disconnected client {}", session.client_id);
                    break;
                }
            }
        }
    }
    Ok(())
}

/// Read, if it exists, a Connect message.

pub fn read_connect(
    context: Arc<Mutex<Context>>,
    mut tcp_stream: TcpStream,
) -> std::io::Result<Arc<Mutex<ClientSession>>> {
    loop {
        if there_are_messages_stream(&tcp_stream) {
            break;
        }
    }

    let fixed_header = FixedHeader::read_from(&mut tcp_stream)?;

    match fixed_header.packet_type {
        CONNECT_PACKET_TYPE => {
            return handle_connect(context, tcp_stream, &fixed_header);
        }
        _ => {}
    }
    panic!("to do");
}

fn read_one_message(
    context: Arc<Mutex<Context>>,
    arc_client_session: Arc<Mutex<ClientSession>>,
) -> std::result::Result<(), Box<dyn error::Error>> {
    let mut client_session = arc_client_session.as_ref().lock().ok().unwrap();

    let fixed_header = FixedHeader::read_from(&mut client_session.tcp_stream)?;

    match fixed_header.packet_type {
        SUBSCRIBE_PACKET_TYPE => handle_subscribe(context, &mut client_session, &fixed_header)?,
        UNSUBSCRIBE_PACKET_TYPE => handle_unsubscribe(&mut client_session, &fixed_header)?,
        PINGREQ_PACKET_TYPE => handle_pingreq(&mut client_session, &fixed_header)?,
        PUBLISH_PACKET_TYPE => handle_publish(context, &mut client_session, &fixed_header)?,
        DISCONNECT_PACKET_TYPE => handle_disconnect(context, &mut client_session)?,
        _ => {}
    }
    Ok(())
}

fn there_are_messages(arc_client_session: Arc<Mutex<ClientSession>>) -> bool {
    let client_session = arc_client_session.as_ref().lock().ok().unwrap();
    return there_are_messages_stream(&client_session.tcp_stream);
}

fn there_are_messages_stream(tcp_stream: &TcpStream) -> bool {
    tcp_stream
        .set_read_timeout(Some(Duration::new(0, 300)))
        .ok();
    let mut buf = [0u8; 1];
    let peek = tcp_stream.peek(&mut buf);
    if peek.is_err() {
        return false;
    }
    tcp_stream.set_read_timeout(None).ok();
    return peek.unwrap() != 0;
}

fn handle_connect(
    context: Arc<Mutex<Context>>,
    mut tcp_stream: TcpStream,
    fixed_header: &FixedHeader,
) -> std::io::Result<Arc<Mutex<ClientSession>>> {
    let connect = Connect::read_from(&mut tcp_stream, fixed_header)?;
    info!("Received Connect {:?}", connect);
    return execute_connect(context, &connect, tcp_stream);
}

fn handle_pingreq(
    client_session: &mut ClientSession,
    _fixed_header: &FixedHeader,
) -> std::io::Result<()> {
    let packet = Pingreq::read_from(&mut client_session.tcp_stream)?;
    info!(
        "Received {:?} from client {}",
        packet, client_session.client_id
    );
    return execute_pingreq(&packet, client_session);
}

fn handle_subscribe(
    _context: Arc<Mutex<Context>>,
    client_session: &mut ClientSession,
    fixed_header: &FixedHeader,
) -> std::io::Result<()> {
    let packet = Subscribe::read_from(&mut client_session.tcp_stream, fixed_header)?;
    info!("Received {:?}", packet);
    return execute_subscribe(&packet, client_session);
}

fn handle_unsubscribe(
    client_session: &mut ClientSession,
    fixed_header: &FixedHeader,
) -> std::io::Result<()> {
    let packet = Unsubscribe::read_from(&mut client_session.tcp_stream, fixed_header)?;
    info!("Received {:?}", packet);
    return execute_unsubscribe(&packet, client_session);
}

fn handle_publish(
    context: Arc<Mutex<Context>>,
    client_session: &mut ClientSession,
    fixed_header: &FixedHeader,
) -> std::io::Result<()> {
    let packet = Publish::read_from(&mut client_session.tcp_stream, fixed_header)?;
    info!("Received {:?}", packet);
    return execute_publish(context, &packet, client_session);
}

fn handle_disconnect(
    context: Arc<Mutex<Context>>,
    client_session: &mut ClientSession,
) -> std::result::Result<(), Box<dyn error::Error>> {
    let packet = Disconnect::read_from(&mut client_session.tcp_stream)?;
    info!(
        "Received {:?} from client: {:?}",
        packet, client_session.client_id
    );
    return execute_disconnect(context, client_session);
}
