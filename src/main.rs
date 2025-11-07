use std::env; // enables using args() function
use std::process; // enables using exit() function

use minigrep::Config; // enables using Config struct

fn main() {
    // Reads command line arguments into a vector
    let args: Vec<String> = env::args().collect();

    let config = Config::build(&args).unwrap_or_else(|err| {
        println!("Problem parsing arguments: {err}");
        process::exit(1);
    });

    println!("Searching for {}", config.query);
    println!("In file {}", config.file_path);

    // No need to use unwrap_or_else here because Ok just returns `()`
    if let Err(e) = minigrep::run(config) {
        println!("Application error: {e}");
        process::exit(1);
    }
}
