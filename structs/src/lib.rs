pub mod authenticated_map;
pub mod config;
pub mod connack;
pub mod connect;
pub mod disconnect;
pub mod fixed_header;
pub mod pingreq;
pub mod pingresp;
pub mod puback;
pub mod publish;
pub mod remaining_length;
pub mod suback;
pub mod subscribe;
pub mod unsuback;
pub mod unsubscribe;

pub mod packet_type;
pub mod utils;

#[cfg(test)]
mod tests {
    #[test]
    fn it_works() {
        let result = 2 + 2;
        assert_eq!(result, 4);
    }
}
