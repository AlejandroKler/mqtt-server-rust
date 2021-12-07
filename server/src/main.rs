mod execute_connect;
mod client_session;
mod execute_pingreq;
mod execute_subscribe;
mod execute_publish;
mod read_message;
mod context;

use std::collections::HashMap;
use std::net::TcpListener;
use std::sync::Arc;
use std::sync::Mutex;
use std::thread;
use tracing::Level;
use tracing::info;
use tracing_appender::non_blocking::{NonBlocking, WorkerGuard};
use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::fmt::TestWriter;
use tracing_subscriber::FmtSubscriber;
use context::Context;
use crate::client_session::ClientSession;
use crate::read_message::{read_messages, read_connect};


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
    let context = Arc::new(Mutex::new(Context{session_map: HashMap::new()}));

    for stream in listener.incoming() {
        match stream {
            Ok(tcp_stream) => {
                let context_clone = context.clone();
                thread::spawn(move || {
                    let client_session = read_connect(context_clone.clone(), tcp_stream);
                    read_messages(context_clone.clone(), client_session).ok();
                });
            }
            Err(error) => eprintln!("Error when tried to use stream. Error = {:?}", error),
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
