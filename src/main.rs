use std::env; // enables using args() function

fn main() {
    // Reads command line arguments into a vector
    let args: Vec<String> = env::args().collect();
    dbg!(args);
}