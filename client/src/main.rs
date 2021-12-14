mod server_client;
mod read_message;
mod menu;

use std::net::TcpStream;
use tracing::Level;
use tracing::info;
use tracing_subscriber::FmtSubscriber;
use structs::config::Config;
use crate::menu::menu_start;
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

    let mut stream = TcpStream::connect(address)?;

    let mut server_session = get_session(&mut stream);

    menu_start(&mut server_session)?;

    Ok(())
}

fn get_session(tcp_stream: &mut TcpStream) -> ServerSession {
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
