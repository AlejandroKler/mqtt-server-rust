mod execute_connect;
mod client_session;
mod execute_pingreq;
mod read_message;

use std::net::TcpListener;
use std::net::TcpStream;
use crate::client_session::ClientSession;
use crate::read_message::read_message;

fn main() -> Result<(), ()> {
    let address = "0.0.0.0:5123".to_owned();
    server_run(&address).expect("No se levantó");
    Ok(())
}

fn server_run(address: &str) -> std::io::Result<()> {
    let listener = TcpListener::bind(address)?;
    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                let mut client_session = get_session(&mut stream);
                read_message(&mut client_session)?;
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

#[cfg(test)]
mod tests {
    #[test]
    fn test_sample_server() {
        assert_eq!(1, 1)
    }
}
