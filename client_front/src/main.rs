mod read_message;
mod server_client;
mod front;
mod menu;

extern crate core;

use std::net::TcpStream;
use std::sync::Arc;
use std::sync::mpsc::{channel};
use std::sync::Mutex;
use std::thread;
use structs::config::Config;
use tracing::info;
use tracing::Level;
use tracing_subscriber::FmtSubscriber;

use crate::read_message::read_messages;
use crate::server_client::ServerSession;
use crate::front::make_front;



fn main() -> Result<(), ()> {
    let config = Config::get_config().unwrap();
    let file_appender = tracing_appender::rolling::never("logs", &config.logging_file);
    let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::TRACE)
        .with_writer(non_blocking)
        .finish();
    tracing::subscriber::set_global_default(subscriber).expect("Setting default subscriber failed");
    client_run(&config.port).unwrap();
    Ok(())
}

fn client_run(address: &str) -> std::io::Result<()> {
    info!("Connected on port {}", address.to_string());

    let stream = TcpStream::connect(address).expect("Error trying to connect");

    let server_session = get_session(stream);

    let arch = Arc::new(Mutex::new(server_session));

    let clone = arch;

    make_front(clone.clone());

    thread::spawn(move || {
        read_messages(clone).ok();
    });

    gtk::main();

    Ok(())
}

fn get_session(tcp_stream: TcpStream) -> ServerSession {
    let (publish_tx, publish_rx) = channel();
    let (puback_tx, puback_rx) = channel();
    ServerSession { tcp_stream, publish_sender: publish_tx, publish_receiver: publish_rx, puback_sender: puback_tx, puback_receiver: puback_rx }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_sample_client() {
        assert_eq!(1, 1)
    }
}
