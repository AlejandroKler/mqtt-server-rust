mod connect;

use std::io::Write;
use std::net::TcpStream;
use crate::connect::Connect;

fn main() -> Result<(), ()> {
    let address = "127.0.0.1:5000".to_owned();
    println!("Conectándome a {:?}", address);
    client_run(&address).unwrap();
    Ok(())
}

fn client_run(address: &str) -> std::io::Result<()> {
    let mut socket = TcpStream::connect(address)?;

    let byte = (16 as u8).to_be_bytes();
    socket.write(&byte)?;

    let connect = Connect{
        protocol: "MQTT".to_owned(),
        username: None,
        password: Some("asd".to_owned()),
        will_retain: true,
        qos: 1,
        will_flag: false,
        clean_session: true
    };
    println!("Enviando: {:?}", connect);
    connect.write_to(&mut socket).unwrap();
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_sample_client() {
        assert_eq!(1, 1)
    }
}
