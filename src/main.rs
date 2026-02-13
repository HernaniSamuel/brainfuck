use brainfuck::{lexer, parser, backend};
use std::env;
use std::fs::File;
use std::io::Read;

fn main() {
    // Catch the filename in args and handle exceptions
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 || !args[1].ends_with(".bf") {
        if args.len() != 2 {
            eprintln!("ERROR: Must have only 2 args! \n Example: 'brainfuck file.bf'");
            std::process::exit(1)
        } else {
            eprintln!("ERROR: Brainfuck only accepts .bf files");
            std::process::exit(1)
        }
    }

    // Now that file is safe to use, lets access its content
    let file_name: String = args[1].clone();
    let mut file = match File::open(&file_name) {
        Ok(file) => file,
        Err(_) => {
            eprintln!("ERROR: File '{}' not found", file_name);
            std::process::exit(1)
        }
    };

    let mut source_code = String::new();
    if let Err(_) = file.read_to_string(&mut source_code) {
        eprintln!("ERROR: Could not read file '{}'", file_name);
        std::process::exit(1)
    }

    // Once we have the arg content, we can call our lexer to generate the tokens
    let lexer = match lexer::tokenize(source_code) {
        Ok(tokens) => tokens,
        Err(e) => {
            eprintln!("ERROR: {}", e);
            std::process::exit(1)
        }
    };

    // With the tokens, lets parse it to check grammar rules
    let parser = match parser::parse(lexer) {
        Ok(nodes) => nodes,
        Err(e) => {
            eprintln!("ERROR: {}", e);
            std::process::exit(1)
        }
    };

    // Interpreter
    backend::interpreter::interpret(parser);
    
}
