use std::env; // enables using args() function
use std::fs; // enables using read_to_string() function
use std::process; // enables using exit() function

fn main() {
    // Reads command line arguments into a vector
    let args: Vec<String> = env::args().collect();

    let config = Config::build(&args).unwrap_or_else(|err| {
        println!("Problem parsing arguments: {err}");
        process::exit(1);
    });

    println!("Searching for {}", config.query);
    println!("In file {}", config.file_path);

    let contents = fs::read_to_string(config.file_path) // reads the file into a string
        .expect("Should have been able to read the file"); // if the file is not found, panic with the message

    println!("With text:\n{contents}");
}

struct Config {
    query: String,
    file_path: String,
}

impl Config {
    fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 3 {
            return Err("not enough arguments"); // String literal, so static lifetime
        }

        let query = args[1].clone();
        let file_path = args[2].clone();

        Ok(Config { query, file_path })
    }
}