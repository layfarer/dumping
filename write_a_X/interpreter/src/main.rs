use std::{fs, path::PathBuf, process};

use clap::{Parser as ClapParser, Subcommand as ClapSubcommand};

use interpreter::{
    environment::Environment,
    evaluate::evaluate,
    parser::Parser,
    statement::Statement,
    token::{Token, TokenError, TokenResult},
    tokenizer::tokenize,
};

#[derive(ClapSubcommand)]
enum Commands {
    Tokenize { filename: PathBuf },
    Parse { filename: PathBuf },
    Run { filename: PathBuf },
    Evaluate { filename: PathBuf },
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

fn parse_source(filename: &PathBuf) -> Parser {
    let results = tokenize_source(filename);
    let mut tokens: Vec<Token> = Vec::new();
    tokenize_process_results(results, |tok| tokens.push(tok), |err| eprintln!("{err}"));
    Parser::new(tokens)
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
            let mut p = parse_source(&filename);
            match p.expression() {
                Ok(v) => println!("{v}"),
                Err(e) => {
                    eprintln!("{e}");
                    process::exit(65);
                }
            }
        }
        Commands::Evaluate { filename } => {
            let mut p = parse_source(&filename);
            let parsed = p.expression().unwrap_or_else(|e| {
                eprintln!("{e}");
                process::exit(70);
            });
            let mut env = Environment::new();

            match evaluate(&parsed, &mut env) {
                Ok(v) => println!("{v}"),
                Err(e) => {
                    eprintln!("{e}");
                    process::exit(65);
                }
            }
        }
        Commands::Run { filename } => {
            let mut p = parse_source(&filename);
            let statements = p.parse().unwrap_or_else(|e| {
                eprintln!("{e}");
                process::exit(65)
            });
            let mut env = Environment::new();

            for statement in statements {
                match statement {
                    Statement::Expression(expression) => {
                        if let Err(e) = evaluate(&expression, &mut env) {
                            eprintln!("{e}");
                            process::exit(70);
                        }
                    }
                    Statement::Print(expression) => match evaluate(&expression, &mut env) {
                        Ok(v) => println!("{v}"),
                        Err(e) => {
                            eprintln!("{e}");
                            process::exit(70);
                        }
                    },
                    Statement::Var(s, expression) => match evaluate(&expression, &mut env) {
                        Ok(v) => env.define(s.clone(), v),
                        Err(e) => {
                            eprintln!("{e}");
                            process::exit(70);
                        }
                    },
                }
            }
        }
    }
}
