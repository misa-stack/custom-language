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
        "let" => Token::Let,
        "fn" => Token::Fn,
        "return" => Token::Return,

        _ => Token::Identifier(buffer.to_string()),
    }
}
pub fn tokenize(input: &str) -> Vec<Token> {
    let mut tokens: Vec<Token> = Vec::new();
    let mut chars = input.chars().peekable();

    while let Some(c) = chars.next() {

        // Whitespace
        if c.is_whitespace() {
            continue;
        }

        // Keywords and identifiers
        if c.is_ascii_alphabetic() || c == '_' {
            let mut buffer = String::from(c);

            while let Some(&next) = chars.peek() {
                if next.is_ascii_alphanumeric() || next == '_' {
                    buffer.push(chars.next().unwrap());
                } else {
                    break;
                }
            }

            tokens.push(classify(&buffer));
        }

        // Numbers
        else if c.is_ascii_digit() {
            let mut buffer = String::from(c);

            while let Some(&next) = chars.peek() {
                if next.is_ascii_digit() {
                    buffer.push(chars.next().unwrap());
                } else {
                    break;
                }
            }

          tokens.push(Token::Number(buffer.parse::<i64>().unwrap()));
        }

        // Operators and delimiters
        else {
            match c {
                '+' => tokens.push(Token::Plus),
                '-' => tokens.push(Token::Minus),
                '*' => tokens.push(Token::Star),
                '/' => tokens.push(Token::Slash),
                '%' => tokens.push(Token::Percent),
                '=' => tokens.push(Token::Equal),

                '(' => tokens.push(Token::LeftParen),
                ')' => tokens.push(Token::RightParen),
                '{' => tokens.push(Token::LeftBrace),
                '}' => tokens.push(Token::RightBrace),
                ';' => tokens.push(Token::Semicolon),
                ',' => tokens.push(Token::Comma),

                _ => panic!("Unexpected character: {}", c),
            }
        }
    }

    tokens.push(Token::Eof);
    tokens
}
