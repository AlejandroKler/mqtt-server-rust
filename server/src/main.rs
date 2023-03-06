mod client_session;
mod context;
mod errors;
mod execute_connect;
mod execute_disconnect;
mod execute_pingreq;
mod execute_puback;
mod execute_publish;
mod execute_subscribe;
mod execute_unsubscribe;
mod execute_last_will_testament;
mod message_store;
mod persisted_session;
mod read_message;
mod session_store;
mod stream_wrapper;
mod wildcard;

use crate::client_session::ClientSession;
use crate::context::Context;
use crate::errors::ShouldDeleteSession;
use crate::message_store::{MessageStore, DEFAULT_PATH, DEFAULT_RETAINED_PATH};
use crate::read_message::{read_connect, read_messages};
use crate::stream_wrapper::StreamWrapper;
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::thread;
use structs::authenticated_map::get_authenticated_map;
use structs::config::Config;
use tracing::error;
use tracing::info;
use tracing::Level;
use tracing_subscriber::FmtSubscriber;

fn main() -> Result<(), ()> {
    let config = Config::get_config().unwrap();
    let file_appender = tracing_appender::rolling::never("logs", &config.logging_file);
    let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::TRACE)
        .with_writer(non_blocking)
        .finish();
    tracing::subscriber::set_global_default(subscriber).expect("Setting default subscriber failed");

    server_run(&config.port).expect("Error trying to run server");
    Ok(())
}

fn server_run(address: &str) -> std::io::Result<()> {
    info!("Server running on port {}", address.to_string());
    let listener = TcpListener::bind(address)?;
    let authenticated_map = get_authenticated_map();
    let context = Arc::new(Mutex::new(Context::new(authenticated_map)));
    let message_store = Arc::new(Mutex::new(MessageStore {
        path: DEFAULT_PATH.to_string(),
    }));
    let retained_message_store = Arc::new(Mutex::new(MessageStore {
        path: DEFAULT_RETAINED_PATH.to_string(),
    }));

    for stream in listener.incoming() {
        match stream {
            Ok(tcp_stream) => {
                let context_clone = context.clone();
                let message_store_clone = message_store.clone();
                let retained_message_store_clone = retained_message_store.clone();
                thread::spawn(move || {
                    if let Ok(client_session) = read_connect(
                        context_clone.clone(),
                        message_store_clone.clone(),
                        StreamWrapper::new(tcp_stream),
                    ) {
                        if let Err(err) = read_messages(
                            context_clone.clone(),
                            message_store_clone,
                            client_session.clone(),
                            retained_message_store_clone,
                        ) {
                            if err.is::<ShouldDeleteSession>() {
                                let mut context_mtx = context_clone.as_ref().lock().ok().unwrap();
                                let cs = client_session.as_ref().lock().unwrap();
                                context_mtx.delete_from_session_map(cs.client_id());
                            }
                        }
                    } else {
                        error!("Connect failed");
                    }
                });
            }
            Err(error) => error!("Error when tried to use stream. Error = {:?}", error),
        }
    }
    Ok(())
}

pub fn disconnect(client_session: Arc<Mutex<ClientSession>>) {
    let mut lock = client_session.lock();
    let session = lock.as_deref_mut().ok().unwrap();
    session.connected = false;
    session.stream.shutdown().unwrap();
    info!("Disconnected client {}", session.client_id());
}
