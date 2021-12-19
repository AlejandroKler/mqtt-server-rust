use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

pub fn get_authenticated_map() -> HashMap<String, String> {
    let mut authenticated_map = HashMap::new();
    if let Ok(lines) = read_lines("authenticated_users.txt") {
        for line in lines {
            if let Ok(line_str) = line {
                let split = line_str.split("=");
                let split_vector: Vec<&str> = split.collect();
                authenticated_map.insert(split_vector[0].to_string(), split_vector[1].to_string());
            }
        }
    }
    return authenticated_map;
}

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}
