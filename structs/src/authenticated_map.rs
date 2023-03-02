use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;
use crate::utils::read_lines;

pub fn get_authenticated_map() -> HashMap<String, String> {
    let mut authenticated_map = HashMap::new();
    if let Ok(lines) = read_lines("authenticated_users.txt") {
        for line in lines.flatten() {
            let split = line.split('=');
            let split_vector: Vec<&str> = split.collect();
            authenticated_map.insert(split_vector[0].to_string(), split_vector[1].to_string());
        }
    }
    authenticated_map
}
