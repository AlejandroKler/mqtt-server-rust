mod server_client;
mod read_message;

use read_message::read_message;
use std::net::TcpStream;
use structs::struct_mother::*;
use crate::server_client::ServerSession;

fn main() -> Result<(), ()> {
    let address = "127.0.0.1:5123".to_owned();
    println!("Conectándome a {:?}", address);
    client_run(&address).unwrap();
    Ok(())
}

fn client_run(address: &str) -> std::io::Result<()> {
    let mut stream = TcpStream::connect(address)?;

    let mut server_session = get_session(&mut stream);

    let protocol = connect();

    println!("Enviando: {:?}", protocol);
    protocol.write_to(&mut server_session.tcp_stream).unwrap();

    listen(&mut server_session).ok();

    Ok(())
}

fn listen(server_session: &mut ServerSession) -> std::io::Result<()> {
    read_message(server_session)?;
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
