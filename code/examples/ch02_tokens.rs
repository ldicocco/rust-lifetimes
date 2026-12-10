// harness: run
//! An enum with a variant that borrows needs a lifetime parameter too, and the
//! parameter belongs to the type, whichever variant a value holds.
//!
//! Run with: `cargo run --example ch02_tokens`

use std::error::Error;
use std::fmt;

// ANCHOR: tokens
#[derive(Debug)]
enum Token<'src> {
    Key(&'src str), // borrows from the input
    Number(u64),    // owns its data
    Equals,
}

#[derive(Debug)]
enum LexError<'src> {
    BadWord { word: &'src str, position: usize },
}

fn tokenize<'src>(line: &'src str) -> Result<Vec<Token<'src>>, LexError<'src>> {
    let mut tokens = Vec::new();
    for (position, word) in line.split_whitespace().enumerate() {
        let token = if word == "=" {
            Token::Equals
        } else if let Ok(n) = word.parse() {
            Token::Number(n)
        } else if word.chars().all(|c| c.is_alphanumeric() || c == '_') {
            Token::Key(word)
        } else {
            return Err(LexError::BadWord { word, position });
        };
        tokens.push(token);
    }
    Ok(tokens)
}
// ANCHOR_END: tokens

// ANCHOR: display
impl fmt::Display for Token<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Token::Key(key) => write!(f, "key {key:?}"),
            Token::Number(n) => write!(f, "number {n}"),
            Token::Equals => f.write_str("equals"),
        }
    }
}

impl fmt::Display for LexError<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let LexError::BadWord { word, position } = self; // the only variant
        write!(f, "bad word {word:?} at position {position}")
    }
}

impl Error for LexError<'_> {}
// ANCHOR_END: display

// ANCHOR: main
fn main() {
    let config = String::from("port = 8080\nname = ???");
    for line in config.lines() {
        match tokenize(line) {
            Ok(tokens) => {
                let shown: Vec<String> = tokens.iter().map(Token::to_string).collect();
                println!("{}", shown.join(", "));
            }
            Err(error) => println!("{error}"),
        }
    }
    // A variant without a borrow still has the type's lifetime parameter,
    // which can be any lifetime at all, `'static` included.
    let always: Token<'static> = Token::Equals;
    println!("{always:?}");
}
// ANCHOR_END: main
