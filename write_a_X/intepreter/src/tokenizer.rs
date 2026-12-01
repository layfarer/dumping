use std::str::Chars;

pub struct Tokenizer<'a> {
    pub iter: Chars<'a>,
    pub current_char: Option<char>,
    pub errors: bool,
}

impl<'a> Tokenizer<'a> {
    pub fn tokenize(&mut self) -> Option<()> {
        let c = self.current_char?;

        match c {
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
        }

        Some(())
    }

    fn advance(&mut self) -> Option<char> {
        self.current_char = self.iter.next();
        self.current_char
    }
}

impl<'a> Iterator for Tokenizer<'a> {
    type Item = ();

    fn next(&mut self) -> Option<Self::Item> {
        let c = self.iter.next()?;
        self.tokenize(c);
        Some(())
    }
}
