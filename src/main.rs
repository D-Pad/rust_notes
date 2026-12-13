mod code_examples;
use code_examples::*;
use std::env::args;


const HELP_STR: &'static str = r#"
Rust code examples. Read the source code and run it by passing the following
options to the compiled binary:
    --arrays : arrays.rs 
    --pairs  : key_value_pairs.rs 
    --vectors: vectors.rs
"#;


enum CliArg {
    Arrays,
    Vectors,
    KeyValuePairs,
    Generics,
    Help,
    UnknownCommand,
}

impl CliArg {
    fn from_str(arg: &str) -> Self {
        match arg {
            "arrays" => CliArg::Arrays,
            "vectors" => CliArg::Vectors,
            "pairs" => CliArg::KeyValuePairs,
            "generics" => CliArg::Generics,
            "help" => CliArg::Help,
            _ => CliArg::UnknownCommand
        }
    }
}

fn main() {

    let cli_args: Vec<String> = args().skip(1).collect();
    let mut show_help: bool = false;

    for arg in cli_args {
        if arg.starts_with("--") {
            match CliArg::from_str(&arg[2..]) {
                CliArg::Arrays => arrays::run(),
                CliArg::Vectors => vectors::run(),
                CliArg::KeyValuePairs => key_value_pairs::run(),
                CliArg::Generics => generics::run(),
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


