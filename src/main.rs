use std::env; // enables using args() function
use std::process; // enables using exit() function

use minigrep::Config; // enables using Config struct

fn main() {
    // Reads command line arguments into a vector
    let args: Vec<String> = env::args().collect();

    // Builds the config from the arguments
    let config = Config::build(env::args()).unwrap_or_else(|err| {
        eprintln!("Problem parsing arguments: {err}");
        process::exit(1);
    });


    // Runs the program
    // No need to use unwrap_or_else here because Ok just returns `()`
    if let Err(e) = minigrep::run(config) {
        eprintln!("Application error: {e}");
        process::exit(1);
    }
}
