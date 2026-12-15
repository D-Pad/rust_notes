mod code_examples;
use code_examples::*;
use std::env::args;


const HELP_STR: &'static str = r#"
Rust code examples. Read the source code and run it by passing the following
options to the compiled binary:
    --array : arrays.rs 
    --pair  : key_value_pairs.rs 
    --vector: vectors.rs
"#;


enum CliArg {
    Arrays,
    Vectors,
    KeyValuePairs,
    Generics,
    Traits,
    Structs,
    Help,
    UnknownCommand,
}

impl CliArg {
    fn from_str(arg: &str) -> Self {
        match arg {
            "array" => CliArg::Arrays,
            "vector" => CliArg::Vectors,
            "pair" => CliArg::KeyValuePairs,
            "generic" => CliArg::Generics,
            "trait" => CliArg::Traits, 
            "struct" => CliArg::Structs, 
            "help" => CliArg::Help,
            _ => CliArg::UnknownCommand
        }
    }
}

fn main() {

    let mut show_help: bool = false;
    let cli_args: Vec<String> = args()
        .skip(1)
        .map(|mut a| {
            match a.ends_with('s') {
                true => { a.pop(); a },
                false => a 
            }
        }) 
        .collect();
    
    for arg in cli_args {
        if arg.starts_with("--") {
            match CliArg::from_str(&arg[2..]) {
                CliArg::Arrays => arrays::run(),
                CliArg::Vectors => vectors::run(),
                CliArg::KeyValuePairs => key_value_pairs::run(),
                CliArg::Generics => generics::run(),
                CliArg::Traits => traits::run(),
                CliArg::Structs => structs::run(),
                CliArg::Help => { show_help = true; }, 
                CliArg::UnknownCommand => {
                    println!("\x1b[1;31mInvalid option: {arg}");
                    show_help = true; 
                }
            }
        }
    }

    if show_help { println!("\x1b[1;32m{HELP_STR}\x1b[0m") };

}


