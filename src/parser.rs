use crate::lexer::Token;

pub fn parse(tokens: &[Token]) -> Result<(), String>
{ 
    let mut position = 0;

    for token in tokens {
        match token {
    // Literals and identifiers
    Token::Number(number) => println!("Number: {}", number),
    Token::Identifier(name) => println!("Identifier: {}", name),

    // Keywords
Token::Let => {
    position += 1;

    // Check variable name
    if !matches!(tokens.get(position), Some(Token::Identifier(_))) {
        return Err("Expected identifier".to_string());
    }

    position += 1;

    // Check assignment operator
    if !matches!(tokens.get(position), Some(Token::Equal)) {
        return Err("Expected '='".to_string());
    }

    position += 1;

    // Check value
    if !matches!(tokens.get(position), Some(Token::Number(_))) {
        return Err("Expected number".to_string());
    }

    position += 1;

    // Check end of statement
    if !matches!(tokens.get(position), Some(Token::Semicolon)) {
        return Err("Expected ';'".to_string());
    }
}
    Token::Fn => println!("Function declaration"),
    Token::Return => println!("Function return"),

    // Arithmetic operators
    Token::Plus => println!("Plus"),
    Token::Minus => println!("Minus"),
    Token::Star => println!("Multiplication"),
    Token::Slash => println!("Division"),
    Token::Percent => println!("Modulo"),

    // Assignment
    Token::Equal => println!("Assignment"),

    // Delimiters
    Token::LeftParen => println!("Left parenthesis"),
    Token::RightParen => println!("Right parenthesis"),
    Token::LeftBrace => println!("Left brace"),
    Token::RightBrace => println!("Right brace"),
    Token::Semicolon => println!("Semicolon"),
    Token::Comma => println!("Comma"),

    // End of input
    Token::Eof => println!("End of input"),
            _ => {}
       
        
         
          
           
        } }


    Ok(())  
}

