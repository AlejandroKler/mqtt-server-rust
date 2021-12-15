pub mod connack;
pub mod connect;
pub mod pingreq;
pub mod pingresp;
pub mod subscribe;
pub mod unsubscribe;
pub mod fixed_header;
pub mod remaining_length;
pub mod suback;
pub mod publish;
pub mod config;
pub mod puback;
pub mod authenticated_map;
pub mod disconnect;
pub mod unsuback;

pub mod struct_mother;
pub mod packet_type;
mod utils;

#[cfg(test)]
mod tests {
    #[test]
    fn it_works() {
        let result = 2 + 2;
        assert_eq!(result, 4);
    }
}
