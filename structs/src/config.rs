use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

#[derive(Debug)]
pub struct Config {
    pub port: String,
    pub logging_file: String,
}

impl Config {
    pub fn get_config() -> std::io::Result<Config> {
        let mut config = Config {
            port: "".to_string(),
            logging_file: "".to_string(),
        };
        if let Ok(lines) = read_lines("config.txt") {
            for line in lines {
                if let Ok(line_str) = line {
                    let split = line_str.split("=");
                    let split_vector: Vec<&str> = split.collect();
                    match split_vector[0] {
                        "port" => config.port = split_vector[1].to_string(),
                        "log" => config.logging_file = split_vector[1].to_string(),
                        _ => println!("Wrong configuration."),
                    }
                }
            }
        }
        return Ok(config);
    }
}

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}
