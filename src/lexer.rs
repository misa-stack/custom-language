#[derive(Debug, PartialEq, Eq)]
pub enum Token {
    Number(i64),
    Identifier(String),

    // Keywords
    Let,
    Fn,
    Return,

    // Arithmetic operators
    Plus,    // +
    Minus,   // -
    Star,    // *
    Slash,   // /
    Percent, // %

    // Assignment
    Equal, // =

    // Delimiters
    LeftParen,  // (
    RightParen, // )
    LeftBrace,  // {
    RightBrace, // }
    Semicolon,  // ;
    Comma,      // ,

    // End of input
    Eof,
}
fn classify(buffer: &str) -> Token {
    match buffer {
        // Keywords
        "let" => Token::Let,
        "fn" => Token::Fn,
        "return" => Token::Return,

        // Arithmetic operators
        "+" => Token::Plus,
        "-" => Token::Minus,
        "*" => Token::Star,
        "/" => Token::Slash,
        "%" => Token::Percent,

        // Assignment
        "=" => Token::Equal,

        // Delimiters
        "(" => Token::LeftParen,
        ")" => Token::RightParen,
        "{" => Token::LeftBrace,
        "}" => Token::RightBrace,
        ";" => Token::Semicolon,
        "," => Token::Comma,

        // Numbers and identifiers
        _ => {
            if let Ok(number) = buffer.parse::<i64>() {
                Token::Number(number)
            } else {
                Token::Identifier(buffer.to_string())
            }
        }
    }
}

pub fn tokenize(input: &str) -> Vec<Token> {
    let mut tokens: Vec<Token> = Vec::new();
    let mut buffer = String::new();

    for c in input.chars() {
        if c.is_whitespace() {
            if !buffer.is_empty() {
                tokens.push(classify(&buffer));
                buffer.clear();
            }
        } else {
            buffer.push(c);
        }
    }

    if !buffer.is_empty() {
        tokens.push(classify(&buffer));
    }
    tokens.push(Token::Eof);
    tokens
}
