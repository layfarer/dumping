//! Lesson 06: structs that borrow, and `&'a T` vs `&self` in methods.

/// `Cursor<'a>` cannot outlive the text it points into.
struct Cursor<'a> {
    rest: &'a str,
}

impl<'a> Cursor<'a> {
    fn new(text: &'a str) -> Self {
        Self { rest: text }
    }

    /// The return type says `'a`: the word borrows from the ORIGINAL text,
    /// not from the cursor. So callers may keep it and call `next_word` again.
    ///
    /// Writing `-> Option<&str>` would apply elision rule 3 and tie the result
    /// to `&mut self`, which locks the cursor while the word is alive.
    fn next_word(&mut self) -> Option<&'a str> {
        let trimmed = self.rest.trim_start();
        if trimmed.is_empty() {
            return None;
        }
        let end = trimmed.find(char::is_whitespace).unwrap_or(trimmed.len());
        let (word, rest) = trimmed.split_at(end);
        self.rest = rest;
        Some(word)
    }
}

/// Two lifetimes keep two independent borrows independent.
struct Search<'t, 'q> {
    text: &'t str,
    query: &'q str,
}

/// `'_` means "there is a lifetime here, but this impl never names it".
impl<'t> Search<'t, '_> {
    fn matches(&self) -> Vec<&'t str> {
        self.text.lines().filter(|l| l.contains(self.query)).collect()
    }
}

fn main() {
    let text = String::from("borrow checker is your friend");

    let mut cursor = Cursor::new(&text);
    let first = cursor.next_word();
    let second = cursor.next_word(); // OK only because the result is `'a`
    println!("{first:?} {second:?}");

    let hits = {
        let query = String::from("check");
        Search { text: &text, query: &query }.matches()
    };
    // `query` and the `Search` value are gone, the hits still point into `text`.
    println!("{hits:?}");
}
