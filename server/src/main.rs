mod connect;
mod pingreq;
mod subscribe;

use std::io::Read;
use std::net::{TcpListener, TcpStream};
use crate::connect::Connect;
use crate::pingreq::Pingreq;
use crate::subscribe::Subscribe;

fn main() -> Result<(), ()> {
    let address = "0.0.0.0:5000".to_owned();
    server_run(&address).expect("No se levantó");
    Ok(())
}

fn server_run(address: &str) -> std::io::Result<()> {
    let listener = TcpListener::bind(address)?;
    let connection = listener.accept()?;
    let mut client_stream : TcpStream = connection.0;
    handle_client(&mut client_stream)?;
    Ok(())
}

fn handle_client(stream: &mut dyn Read) -> std::io::Result<()> {
    let mut byte_buffer = [0u8; 1];
    stream.read_exact(&mut byte_buffer)?;
    let byte = u8::from_be_bytes(byte_buffer);
    let n = byte >> 4;

    match n {
        1 => handle_connect(stream),
        8 => handle_subscribe(stream),
        12 => handle_pingreq(stream),
        _ => {}
    }
    Ok(())
}

fn handle_connect(stream: &mut dyn Read) {
    let connect = Connect::read_from(stream);
    println!("Recibió connect {:?}", connect);
}

fn handle_pingreq(stream: &mut dyn Read) {
    let packet = Pingreq::read_from(stream);
    println!("Recibió pingreq {:?}", packet);
}

fn handle_subscribe(stream: &mut dyn Read) {
    let packet = Subscribe::read_from(stream);
    println!("Recibió subscribe {:?}", packet);
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_sample_server() {
        assert_eq!(1, 1)
    }
}
