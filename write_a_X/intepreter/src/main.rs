mod tokenizer;

use std::env;
use std::fs;
use std::str::Chars;

fn tokenize(chars: Chars) {
    chars.for_each(|c| match c {
        '+' => println!("("),
        '-' => println!("("),
        '*' => println!("("),
        '/' => println!("("),
        ';' => println!("("),
        ',' => println!("("),
        '.' => println!("("),
        '(' => println!("("),
        ')' => println!(")"),
        '{' => println!("{{"),
        '}' => println!("}}"),
        other => println!("Other: {other}"),
    });
}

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

            tokenize(file_content.chars());
            println!("EOF null");
        }
        _ => eprintln!("Unknown command: {command}"),
    }
}
