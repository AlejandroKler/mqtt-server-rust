mod server_client;
mod read_message;
mod menu;

use std::net::TcpStream;
use std::sync::Arc;
use std::sync::Mutex;
use std::thread;
use tracing::Level;
use tracing::info;
use tracing_subscriber::FmtSubscriber;
use structs::config::Config;
use crate::menu::menu_start;
use crate::read_message::read_messages;
use crate::server_client::ServerSession;

fn main() -> Result<(), ()> {
    let config = Config::get_config().unwrap();
    let file_appender = tracing_appender::rolling::never("logs", config.logging_file.to_string());
    let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::TRACE)
        .with_writer(non_blocking)
        .finish();
    tracing::subscriber::set_global_default(subscriber).expect("Setting default subscriber failed");
    client_run(&config.port.to_string()).unwrap();
    Ok(())
}

fn client_run(address: &str) -> std::io::Result<()> {
    info!("Connected on port {}", address.to_string());

    let stream = TcpStream::connect(address)?;

    let server_session = get_session(stream);

    let arch = Arc::new(Mutex::new(server_session));

    let clone = arch.clone();
    thread::spawn(move || {
        menu_start(clone).ok();
    });

    read_messages(arch.clone())?;
    
    Ok(())
}

fn get_session(tcp_stream: TcpStream) -> ServerSession {
    ServerSession{
        tcp_stream,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_sample_client() {
        assert_eq!(1, 1)
    }
}
