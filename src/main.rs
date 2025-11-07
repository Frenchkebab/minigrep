use std::env; // enables using args() function

fn main() {
    // Reads command line arguments into a vector
    let args: Vec<String> = env::args().collect();
    
    // &args[0] is the name of the program
    let query = &args[1];
    let file_path = &args[2];

    println!("Searching for {}", query);
    println!("In file {}", file_path);
}