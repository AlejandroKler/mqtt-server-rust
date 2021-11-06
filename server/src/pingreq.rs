use std::io::{Read};

#[derive(Debug)]
pub struct Pingreq {

}

impl Pingreq {
    pub fn read_from(_stream: &mut dyn Read) -> std::io::Result<Pingreq> {
        Ok(Pingreq{})
    }
}