mod lexer;
mod parser;

use std::{env, fs, process};

use crate::lexer::tokenizer::tokenize;
use crate::parser::Parser;

fn main() {
    let args: Vec<_> = env::args().collect();
    if args.len() < 3 {
        eprintln!("Usage: {} tokenize <filename>", args[0]);
        return;
    }

    let command = &args[1];
    let filename = &args[2];

    match command.as_str() {
        "tokenize" => {
            let file_content = fs::read_to_string(filename).unwrap_or_else(|_| {
                eprintln!("failed to read file {filename}");
                String::new()
            });
            let mut errors = false;
            let results = tokenize(file_content.chars().peekable());

            for res in results {
                match res {
                    Ok(tok) => println!("{tok}"),
                    Err(e) => {
                        eprintln!("{e}");
                        errors = true;
                    }
                }
            }
            if errors {
                process::exit(65);
            }
        }
        "parse" => {
            let file_content = fs::read_to_string(filename).unwrap_or_else(|_| {
                eprintln!("Failed to read file {filename}");
                String::new()
            });
            let mut errors = false;
            let results = tokenize(file_content.chars().peekable());
            let mut tokens = Vec::new();
            for res in results {
                match res {
                    Ok(token) => tokens.push(token),
                    Err(e) => {
                        eprintln!("{e}");
                        errors = true;
                    }
                }
            }
            if errors {
                process::exit(65);
            }

            let mut p = Parser::new(tokens);
            match p.expression() {
                Ok(v) => println!("{v}"),
                Err(e) => {
                    eprintln!("{e}");
                    process::exit(65);
                }
            }
        }
        _ => eprintln!("Unknown command: {command}"),
    }
}
