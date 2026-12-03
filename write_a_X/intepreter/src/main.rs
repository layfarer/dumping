mod lexer;

use std::{env, fs, process};

use crate::lexer::{
    token::{MULTI_CHARACTER_LEXEMES, SINGLE_CHARACTER_LEXEMES, TokenType, build_lexemes_map},
    tokenizer::Tokenizer,
};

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

            let mut tokenizer = Tokenizer {
                iter: file_content.chars().peekable(),
                current_character: None,
                current_line: 1,
                errors: false,
                sc_lexemes: build_lexemes_map(SINGLE_CHARACTER_LEXEMES),
                mc_lexemes: build_lexemes_map(MULTI_CHARACTER_LEXEMES),
            };
            tokenizer.advance();

            for token in &mut tokenizer {
                match token {
                    Ok(tok) => match tok.ttype {
                        TokenType::Comment | TokenType::Whitespace | TokenType::Newline => continue,
                        _ => println!("{tok}"),
                    },
                    Err(e) => eprintln!("{e}"),
                }
            }
            if tokenizer.errors {
                process::exit(1);
            }

            println!("EOF null");
        }
        _ => eprintln!("Unknown command: {command}"),
    }
}
