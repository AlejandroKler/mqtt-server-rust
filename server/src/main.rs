mod execute_connect;
mod client_session;
mod execute_pingreq;
mod read_message;

use std::net::TcpListener;
use std::net::TcpStream;
use std::thread;
use tracing::Level;
use tracing::info;
use tracing_appender::non_blocking::{NonBlocking, WorkerGuard};
use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::fmt::TestWriter;
use tracing_subscriber::FmtSubscriber;
use crate::client_session::ClientSession;
use crate::read_message::read_messages;

fn main() -> Result<(), ()> {
    let file_appender = tracing_appender::rolling::never("logs", "server.log");
    let (non_blocking, guard) = tracing_appender::non_blocking(file_appender);
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::TRACE)
        .with_writer(non_blocking)
        .finish();
    tracing::subscriber::set_global_default(subscriber).expect("Setting default subscriber failed");

    let address = "0.0.0.0:5123".to_owned();
    info!("Server is running on port 0.0.0.0:5123");
    server_run(&address).expect("Error trying to run server");
    Ok(())
}

fn server_run(address: &str) -> std::io::Result<()> {
    let listener = TcpListener::bind(address)?;
    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                thread::spawn(move || {
                    execute_client(&mut stream);
                });
            }
            Err(error) => eprintln!("Error when tried to use stream. Error = {:?}", error),
        }
    }
    Ok(())
}

fn execute_client(stream: &mut TcpStream) {
    let mut client_session = get_session(stream);
    read_messages(&mut client_session).ok();
}

fn get_session(tcp_stream: &mut TcpStream) -> ClientSession {
    ClientSession{
        tcp_stream,
        connected: false
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_sample_server() {
        assert_eq!(1, 1)
    }
}
