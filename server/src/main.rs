mod pingreq;

use std::io::Read;
use std::net::{TcpListener};
use structs::subscribe::Subscribe;
use structs::connect::Connect;
use structs::unsubscribe::Unsubscribe;
use crate::pingreq::Pingreq;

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
                handle_client(&mut stream)?;
            }
            Err(error) => eprintln!("Error when tried to use stream. Error = {:?}", error),
        }
    }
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
        10 => handle_unsubscribe(stream),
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

fn handle_unsubscribe(stream: &mut dyn Read) {
    let packet = Unsubscribe::read_from(stream);
    println!("Recibió unsubscribe {:?}", packet);
}


#[cfg(test)]
mod tests {
    #[test]
    fn test_sample_server() {
        assert_eq!(1, 1)
    }
}
