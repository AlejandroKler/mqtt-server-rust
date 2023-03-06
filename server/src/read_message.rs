use std::{
    error,
    sync::{Arc, Mutex},
    time::Duration,
};
use structs::disconnect::Disconnect;
use structs::puback::Puback;
use structs::{
    connect::Connect,
    fixed_header::FixedHeader,
    packet_type::{
        CONNECT_PACKET_TYPE, DISCONNECT_PACKET_TYPE, PING_REQ_PACKET_TYPE, PUBLISH_PACKET_TYPE,
        PUB_ACK_PACKET_TYPE, SUBSCRIBE_PACKET_TYPE, UNSUBSCRIBE_PACKET_TYPE,
    },
    pingreq::Pingreq,
    publish::Publish,
    subscribe::Subscribe,
    unsubscribe::Unsubscribe,
};
use tracing::info;

use crate::execute_disconnect::execute_disconnect;
use crate::execute_puback::execute_puback;
use crate::execute_unsubscribe::execute_unsubscribe;
use crate::execute_last_will_testament::execute_last_will_publish;
use crate::message_store::MessageStore;
use crate::stream_wrapper::StreamWrapper;
use crate::{
    client_session::ClientSession, context::Context, disconnect, execute_connect::execute_connect,
    execute_pingreq::execute_pingreq, execute_publish::execute_publish,
    execute_subscribe::execute_subscribe,
};
use crate::errors::MyError;

/// Read, if it exists, a message from the customer

pub fn read_messages(
    context: Arc<Mutex<Context>>,
    message_store: Arc<Mutex<MessageStore>>,
    client_session: Arc<Mutex<ClientSession>>,
    retained_message_store: Arc<Mutex<MessageStore>>,
) -> Result<(), Box<dyn error::Error>> {
    loop {
        match there_are_messages(client_session.clone(), context.clone(), message_store.clone(), retained_message_store.clone()) {
            Ok(value) =>
                if value {
                    match read_one_message(
                        context.clone(),
                        message_store.clone(),
                        retained_message_store.clone(),
                        client_session.clone(),
                    ) {
                        Ok(_) => continue,
                        Err(_) => {
                            // TODO chequear si el error es de ShouldDisconnect
                            disconnect(client_session);
                            break;
                        }
                    }
                }
            Err(_) => {
                break;
            }
        }
    }
    Ok(())
}

/// Read, if it exists, a Connect message.

pub fn read_connect(
    context: Arc<Mutex<Context>>,
    message_store: Arc<Mutex<MessageStore>>,
    mut stream: StreamWrapper,
) -> std::io::Result<Arc<Mutex<ClientSession>>> {
    loop {
        match there_are_messages_stream(&stream) {
            Ok(value) => if value { break; }
            Err(_) => {
                continue;
            }
        }
    }

    let fixed_header = FixedHeader::read_from(stream.read())?;

    if fixed_header.packet_type == CONNECT_PACKET_TYPE {
        return handle_connect(context, message_store, stream, &fixed_header);
    }

    panic!("to do");
}

fn read_one_message(
    context: Arc<Mutex<Context>>,
    message_store: Arc<Mutex<MessageStore>>,
    retained_message_store: Arc<Mutex<MessageStore>>,
    arc_client_session: Arc<Mutex<ClientSession>>,
) -> Result<(), Box<dyn error::Error>> {
    let mut client_session = arc_client_session.as_ref().lock().ok().unwrap();

    let fixed_header = FixedHeader::read_from(client_session.stream.read())?;

    match fixed_header.packet_type {
        SUBSCRIBE_PACKET_TYPE => handle_subscribe(
            context,
            &mut client_session,
            retained_message_store,
            &fixed_header,
        )?,
        UNSUBSCRIBE_PACKET_TYPE => handle_unsubscribe(context, &mut client_session, &fixed_header)?,
        PING_REQ_PACKET_TYPE => handle_pingreq(&mut client_session, &fixed_header)?,
        PUBLISH_PACKET_TYPE => handle_publish(
            context,
            message_store,
            retained_message_store,
            &mut client_session,
            &fixed_header,
        )?,
        DISCONNECT_PACKET_TYPE => handle_disconnect(message_store, &mut client_session)?,
        PUB_ACK_PACKET_TYPE => handle_puback(message_store, &mut client_session)?,
        _ => {}
    }
    Ok(())
}

fn there_are_messages(arc_client_session: Arc<Mutex<ClientSession>>, arc: Arc<Mutex<Context>>, message_store: Arc<Mutex<MessageStore>>, retained_message_store: Arc<Mutex<MessageStore>>) -> Result<bool, Box<MyError>> {
    let mut client_session = arc_client_session.as_ref().lock().ok().unwrap();
    let result = there_are_messages_stream(&client_session.stream);
    return match result {
        Ok(value) => {
            return Ok(value)
        }
        Err(error) => {
            // Handle the error case
            handle_last_will_and_testament(arc, &mut client_session, message_store).expect("TODO: panic message");
            Err(error)
        }
    }
}

fn there_are_messages_stream(stream: &StreamWrapper) -> Result<bool, Box<MyError>> {
    stream
        .set_read_timeout(Some(Duration::new(0, 300)))
        .ok();
    let mut buf = [0u8; 1];
    let peek = stream.peek(&mut buf);
    if peek.is_err() {
        return Ok(false)
    }
    stream.set_read_timeout(None).ok();
    if peek.unwrap() > 0 {
        return Ok(true)
    }
    // Connection was closed
    Err(Box::new(MyError::new("Connection closed")))
}

fn handle_last_will_and_testament(context: Arc<Mutex<Context>>,
                                  client_session: &mut ClientSession,
                                  message_store: Arc<Mutex<MessageStore>>) -> std::io::Result<()> {
    execute_last_will_publish(context, message_store, client_session)
}

fn handle_connect(
    context: Arc<Mutex<Context>>,
    message_store: Arc<Mutex<MessageStore>>,
    mut stream: StreamWrapper,
    fixed_header: &FixedHeader,
) -> std::io::Result<Arc<Mutex<ClientSession>>> {
    let connect = Connect::read_from(stream.read(), fixed_header)?;
    info!("Received Connect {:?}", connect);
    execute_connect(context, message_store, &connect, stream)
}

fn handle_pingreq(
    client_session: &mut ClientSession,
    _fixed_header: &FixedHeader,
) -> std::io::Result<()> {
    let packet = Pingreq::read_from(client_session.stream.read())?;
    info!(
        "Received {:?} from client {}",
        packet,
        client_session.client_id()
    );
    execute_pingreq(&packet, client_session)
}

fn handle_subscribe(
    context: Arc<Mutex<Context>>,
    client_session: &mut ClientSession,
    retained_message_store: Arc<Mutex<MessageStore>>,
    fixed_header: &FixedHeader,
) -> std::io::Result<()> {
    let packet = Subscribe::read_from(client_session.stream.read(), fixed_header)?;
    info!("Received {:?}", packet);
    execute_subscribe(context, &packet, client_session, retained_message_store)
}

fn handle_unsubscribe(
    context: Arc<Mutex<Context>>,
    client_session: &mut ClientSession,
    fixed_header: &FixedHeader,
) -> std::io::Result<()> {
    let packet = Unsubscribe::read_from(client_session.stream.read(), fixed_header)?;
    info!("Received {:?}", packet);
    execute_unsubscribe(context, &packet, client_session)
}

fn handle_publish(
    context: Arc<Mutex<Context>>,
    message_store: Arc<Mutex<MessageStore>>,
    retained_message_store: Arc<Mutex<MessageStore>>,
    client_session: &mut ClientSession,
    fixed_header: &FixedHeader,
) -> std::io::Result<()> {
    let packet = Publish::read_from(client_session.stream.read(), fixed_header)?;
    info!("Received {:?}", packet);
    execute_publish(
        context,
        message_store,
        retained_message_store,
        &packet,
        client_session,
    )
}

fn handle_puback(
    message_store: Arc<Mutex<MessageStore>>,
    client_session: &mut ClientSession,
) -> std::io::Result<()> {
    let packet = Puback::read_from(client_session.stream.read())?;
    info!("Received {:?}", packet);
    execute_puback(message_store, &packet, client_session)
}

fn handle_disconnect(
    message_store: Arc<Mutex<MessageStore>>,
    client_session: &mut ClientSession,
) -> Result<(), Box<dyn error::Error>> {
    let packet = Disconnect::read_from(client_session.stream.read())?;
    info!(
        "Received {:?} from client: {:?}",
        packet,
        client_session.client_id()
    );
    execute_disconnect(message_store, client_session)
}
