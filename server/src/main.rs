mod execute_connect;
mod client_session;
mod execute_pingreq;

use std::io::Read;
use std::net::TcpListener;
use std::net::TcpStream;
use structs::connect::Connect;
use structs::subscribe::Subscribe;
use structs::unsubscribe::Unsubscribe;
use structs::pingreq::Pingreq;
use crate::client_session::ClientSession;
use crate::execute_connect::execute_connect;
use crate::execute_pingreq::execute_pingreq;

fn main() -> Result<(), ()> {
    let address = "0.0.0.0:5000".to_owned();
    server_run(&address).expect("No se levantó");
    Ok(())
}

fn server_run(address: &str) -> std::io::Result<()> {
    let listener = TcpListener::bind(address)?;
    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                let mut client_session = get_session(&mut stream);
                handle_client(&mut client_session)?;
            }
            Err(error) => eprintln!("Error when tried to use stream. Error = {:?}", error),
        }
    }
    Ok(())
}

fn get_session(tcp_stream: &mut TcpStream) -> ClientSession {
    ClientSession{
        tcp_stream,
        connected: false
    }
}

fn handle_client(client_session: &mut ClientSession) -> std::io::Result<()> {
    let mut byte_buffer = [0u8; 1];
    let stream = &mut client_session.tcp_stream;
    stream.read_exact(&mut byte_buffer)?;
    let byte = u8::from_be_bytes(byte_buffer);
    let n = byte >> 4;

    match n {
        1 => handle_connect(client_session),
        8 => handle_subscribe(client_session),
        10 => handle_unsubscribe(client_session),
        12 => handle_pingreq(client_session),
        _ => {}
    }
    Ok(())
}

fn handle_connect(client_session: &mut ClientSession) {
    let connect = Connect::read_from(client_session.tcp_stream).unwrap();
    println!("Recibió connect {:?}", connect);
    execute_connect(&connect, client_session);
}

fn handle_pingreq(client_session: &mut ClientSession) {
    let packet = Pingreq::read_from(client_session.tcp_stream).unwrap();
    println!("Recibió pingreq {:?}", packet);
    execute_pingreq(&packet, client_session);
}

fn handle_subscribe(client_session: &mut ClientSession) {
    let packet = Subscribe::read_from(client_session.tcp_stream).unwrap();
    println!("Recibió subscribe {:?}", packet);
}

fn handle_unsubscribe(client_session: &mut ClientSession) {
    let packet = Unsubscribe::read_from(client_session.tcp_stream).unwrap();
    println!("Recibió unsubscribe {:?}", packet);
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_sample_server() {
        assert_eq!(1, 1)
    }
}
