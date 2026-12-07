use std::{fs, path::PathBuf, process};

use clap::{Parser as ClapParser, Subcommand as ClapSubcommand};

use interpreter::token::{Token, TokenError, TokenResult};
use interpreter::tokenizer::tokenize;
use interpreter::parser::Parser;

#[derive(ClapSubcommand)]
enum Commands {
    Parse { filename: PathBuf },
    Tokenize { filename: PathBuf },
}

#[derive(ClapParser)]
#[command(version, about, long_about = None)]
struct Args {
    #[command(subcommand)]
    command: Commands,
}

fn tokenize_process_results(
    results: Vec<TokenResult>,
    mut ok: impl FnMut(Token),
    err: impl Fn(TokenError),
) {
    let mut errors = false;
    for res in results {
        match res {
            Ok(token) => ok(token),
            Err(e) => {
                err(e);
                errors = true;
            }
        }
    }
    errors.then(|| process::exit(65));
}

fn tokenize_source(filename: &PathBuf) -> Vec<TokenResult> {
    let file_content = fs::read_to_string(filename).unwrap_or_else(|_| {
        eprintln!("failed to read file {}", filename.display());
        String::new()
    });
    tokenize(file_content.chars().peekable())
}

fn main() {
    let args = Args::parse();

    match args.command {
        Commands::Tokenize { filename } => {
            let results = tokenize_source(&filename);
            tokenize_process_results(
                results,
                |token| println!("{token}"),
                |err| eprintln!("{err}"),
            );
        }
        Commands::Parse { filename } => {
            let results = tokenize_source(&filename);
            let mut tokens: Vec<Token> = Vec::new();
            tokenize_process_results(results, |tok| tokens.push(tok), |err| eprintln!("{err}"));

            let mut p = Parser::new(tokens);
            match p.expression() {
                Ok(v) => println!("{v}"),
                Err(e) => {
                    eprintln!("{e}");
                    process::exit(65);
                }
            }
        }
    }
}
