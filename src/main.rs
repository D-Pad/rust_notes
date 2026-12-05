mod code_examples;
use std::env::args;


fn main() {

    let cli_args: Vec<String> = args().skip(1).collect();
    println!("ARGS: {cli_args:?}"); 
    code_examples::key_value_pairs::run(); 

}


