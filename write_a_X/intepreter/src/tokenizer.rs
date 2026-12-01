use std::str::Chars;

pub struct Tokenizer<'a> {
    pub iter: Chars<'a>,
    pub errors: bool,
}

impl<'a> Tokenizer<'a> {
    pub fn tokenize(&mut self) {
        self.iter.clone().for_each(|c| match c {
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
            other => {
                self.errors = true;
                eprintln!("unexpected character: {other}");
            }
        });
    }
}
