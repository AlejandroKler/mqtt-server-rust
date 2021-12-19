mod context;
mod client_session;
mod read_message;
mod execute_pingreq;
mod execute_publish;
mod execute_connect;
mod execute_subscribe;
mod wildcard;
mod execute_disconnect;
mod execute_unsubscribe;
mod errors;

use std::collections::HashMap;
use std::net::{TcpListener};
use std::sync::{Arc, Mutex};
use std::thread;
use structs::authenticated_map::get_authenticated_map;
use tracing::Level;
use tracing::info;
use tracing::error;
use tracing_subscriber::FmtSubscriber;
use structs::config::Config;
use crate::context::Context;
use crate::read_message::{read_connect, read_messages};

fn main() -> Result<(), ()> {
    let config = Config::get_config().unwrap();
    let file_appender = tracing_appender::rolling::never("logs", config.logging_file.to_string());
    let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::TRACE)
        .with_writer(non_blocking)
        .finish();
    tracing::subscriber::set_global_default(subscriber).expect("Setting default subscriber failed");

    server_run(&config.port.to_owned()).expect("Error trying to run server");
    Ok(())
}


fn server_run(address: &str) -> std::io::Result<()> {
    info!("Server running on port {}", address.to_string());
    let listener = TcpListener::bind(address)?;
    let authenticated_map = get_authenticated_map();
    let context = Arc::new(Mutex::new(Context {
        session_map: HashMap::new(),
        authentication_map: authenticated_map
    }));

    for stream in listener.incoming() {
        match stream {
            Ok(tcp_stream) => {
                let context_clone = context.clone();
                thread::spawn(move || {
                    if let Ok(client_session) = read_connect(context_clone.clone(), tcp_stream) {
                        read_messages(context_clone.clone(), client_session).ok();
                    } else {
                        error!("Connect fail");
                    }                
                });
            }
            Err(error) => error!("Error when tried to use stream. Error = {:?}", error),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_sample_server() {
        assert_eq!(1, 1)
    }
}
