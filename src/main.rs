use std::env; // enables using args() function
use std::fs; // enables using read_to_string() function

fn main() {
    // Reads command line arguments into a vector
    let args: Vec<String> = env::args().collect();

    // &args[0] is the name of the program
    let query = &args[1];
    let file_path = &args[2];

    println!("Searching for {}", query);
    println!("In file {}", file_path);

    let contents = fs::read_to_string(file_path) // reads the file into a string
        .expect("Should have been able to read the file"); // if the file is not found, panic with the message

    println!("With text:\n{contents}");
}
