use crate::server_client::ServerSession;
use std::sync::{Arc, Mutex, MutexGuard};
use structs::connect::Connect;
use structs::disconnect::Disconnect;
use structs::puback::Puback;
use structs::publish::Publish;
use structs::subscribe::{Subscribe};
use structs::unsubscribe::Unsubscribe;

pub(crate) fn send_publish(server_session: Arc<Mutex<ServerSession>>, publish: &Publish) -> std::io::Result<()> {
    let mut mutex = server_session.as_ref().lock().ok().unwrap();
    publish.write_to(&mut mutex.tcp_stream)?;

    Ok(())
}

pub(crate) fn send_connect(server_session: Arc<Mutex<ServerSession>>, connect: &Connect) -> std::io::Result<()> {
    let mut mutex = server_session.as_ref().lock().ok().unwrap();
    connect.write_to(&mut mutex.tcp_stream)?;

    Ok(())
}

pub(crate) fn send_subscribe(server_session: Arc<Mutex<ServerSession>>, subscribe: &Subscribe) -> std::io::Result<()> {
    let mut mutex = server_session.as_ref().lock().ok().unwrap();
    subscribe.write_to(&mut mutex.tcp_stream)?;

    Ok(())
}

pub(crate) fn send_unsubscribe(server_session: Arc<Mutex<ServerSession>>, unsubscribe: &Unsubscribe) -> std::io::Result<()> {
    let mut mutex = server_session.as_ref().lock().ok().unwrap();
    unsubscribe.write_to(&mut mutex.tcp_stream)?;

    Ok(())
}

pub(crate) fn send_disconnect(server_session: Arc<Mutex<ServerSession>>) -> std::io::Result<()> {
    let d = Disconnect {};
    let mut mutex = server_session.as_ref().lock().ok().unwrap();
    d.write_to(&mut mutex.tcp_stream)?;
    Ok(())
}
