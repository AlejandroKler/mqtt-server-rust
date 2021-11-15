mod server_client;

use structs::connack::Connack;
use std::io::{Read,Write};
use std::net::TcpStream;
use structs::struct_mother::*;
use crate::server_client::ServerSession;

fn main() -> Result<(), ()> {
    let address = "127.0.0.1:5000".to_owned();
    println!("Conectándome a {:?}", address);
    client_run(&address).unwrap();
    Ok(())
}

fn client_run(address: &str) -> std::io::Result<()> {
    let mut stream = TcpStream::connect(address)?;

    let mut server_session = get_session(&mut stream);

    let byte = (16_u8).to_be_bytes(); // 128
    server_session.tcp_stream.write_all(&byte).expect("Error when tried to send message.");

    let protocol = connect();

    println!("Enviando: {:?}", protocol);
    protocol.write_to(&mut server_session.tcp_stream).unwrap();

    listen(&mut server_session).ok();

    Ok(())
}

fn listen(server_session: &mut ServerSession) -> std::io::Result<()> {
    let stream = &mut server_session.tcp_stream;

    let mut byte_buffer = [0u8; 1];
    stream.read_exact(&mut byte_buffer)?;
    let byte = u8::from_be_bytes(byte_buffer);
    let n = byte >> 4;

    match n {
        2 => handle_connack(server_session),
        _ => {}
    }
    Ok(())
}

fn get_session(tcp_stream: &mut TcpStream) -> ServerSession {
    ServerSession{
        tcp_stream,
    }
}

fn handle_connack(server_session: &mut ServerSession) {
    let packet = Connack::read_from(server_session.tcp_stream).unwrap();
    println!("Recibió {:?}", packet);
    //execute_connack(&packet, client_session);
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_sample_client() {
        assert_eq!(1, 1)
    }
}
