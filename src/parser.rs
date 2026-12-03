use crate::lexer::Token;


// Helper functions


fn consume(
    tokens: &[Token],
    position: &mut usize,
    expected: Token,
) -> bool {
    if tokens.get(*position) == Some(&expected) {
        *position += 1;
        true
    } else {
        false
    }
}

fn expect(
    tokens: &[Token],
    position: &mut usize,
    expected: Token,
) -> Result<(), String> {
    if consume(tokens, position, expected) {
        Ok(())
    } else {
        Err(format!(
            "Unexpected token {:?} at position {}",
            tokens.get(*position),
            *position
        ))
    }
}

fn expect_identifier(
    tokens: &[Token],
    position: &mut usize,
) -> Result<(), String> {
    if matches!(tokens.get(*position), Some(Token::Identifier(_))) {
        *position += 1;
        Ok(())
    } else {
        Err("Expected identifier".to_string())
    }
}


// Expressions


fn parse_value(
    tokens: &[Token],
    position: &mut usize,
) -> Result<(), String> {
    match tokens.get(*position) {
        Some(Token::Number(_)) => {
            *position += 1;
        }

        Some(Token::Identifier(_)) => {
            *position += 1;

            // Identifier followed by parentheses = function call
            if matches!(tokens.get(*position), Some(Token::LeftParen)) {
                parse_arguments(tokens, position)?;
            }
        }

        Some(Token::LeftParen) => {
            *position += 1;

            parse_expression(tokens, position)?;

            expect(tokens, position, Token::RightParen)?;
        }

        _ => {
            return Err("Expected expression value".to_string());
        }
    }

    Ok(())
}

fn parse_expression(
    tokens: &[Token],
    position: &mut usize,
) -> Result<(), String> {
    parse_value(tokens, position)?;

    while matches!(
        tokens.get(*position),
        Some(
            Token::Plus
                | Token::Minus
                | Token::Star
                | Token::Slash
                | Token::Percent
        )
    ) {
        *position += 1;

        parse_value(tokens, position)?;
    }

    Ok(())
}


// Variable declarations


fn parse_let(
    tokens: &[Token],
    position: &mut usize,
) -> Result<(), String> {
    expect(tokens, position, Token::Let)?;

    expect_identifier(tokens, position)?;

    expect(tokens, position, Token::Equal)?;

    parse_expression(tokens, position)?;

    expect(tokens, position, Token::Semicolon)?;

    Ok(())
}


// Function arguments


fn parse_arguments(
    tokens: &[Token],
    position: &mut usize,
) -> Result<(), String> {
    expect(tokens, position, Token::LeftParen)?;

    if !consume(tokens, position, Token::RightParen) {
        loop {
            parse_expression(tokens, position)?;

            if !consume(tokens, position, Token::Comma) {
                break;
            }
        }

        expect(tokens, position, Token::RightParen)?;
    }

    Ok(())
}


// Function declarations


fn parse_fn(
    tokens: &[Token],
    position: &mut usize,
) -> Result<(), String> {
    expect(tokens, position, Token::Fn)?;

    expect_identifier(tokens, position)?;

    expect(tokens, position, Token::LeftParen)?;

    // Function parameters
    if !consume(tokens, position, Token::RightParen) {
        loop {
            expect_identifier(tokens, position)?;

            if !consume(tokens, position, Token::Comma) {
                break;
            }
        }

        expect(tokens, position, Token::RightParen)?;
    }

    expect(tokens, position, Token::LeftBrace)?;

    // Function body
    while !consume(tokens, position, Token::RightBrace) {
        if matches!(tokens.get(*position), Some(Token::Eof) | None) {
            return Err("Expected '}'".to_string());
        }

        parse_statement(tokens, position, true)?;
    }

    Ok(())
}


// Return statements


fn parse_return(
    tokens: &[Token],
    position: &mut usize,
) -> Result<(), String> {
    expect(tokens, position, Token::Return)?;

    // Allow return without a value
    if consume(tokens, position, Token::Semicolon) {
        return Ok(());
    }

    parse_expression(tokens, position)?;

    expect(tokens, position, Token::Semicolon)?;

    Ok(())
}


// Assignment or function call


fn parse_identifier(
    tokens: &[Token],
    position: &mut usize,
) -> Result<(), String> {
    expect_identifier(tokens, position)?;

    match tokens.get(*position) {
        Some(Token::Equal) => {
            *position += 1;

            parse_expression(tokens, position)?;
        }

        Some(Token::LeftParen) => {
            parse_arguments(tokens, position)?;
        }

        _ => {
            return Err("Expected assignment or function call".to_string());
        }
    }

    expect(tokens, position, Token::Semicolon)?;

    Ok(())
}


// Statement parser


fn parse_statement(
    tokens: &[Token],
    position: &mut usize,
    inside_function: bool,
) -> Result<(), String> {
    match tokens.get(*position) {
        Some(Token::Let) => {
            parse_let(tokens, position)
        }

        Some(Token::Fn) => {
            if inside_function {
                return Err("Nested functions are not supported".to_string());
            }

            parse_fn(tokens, position)
        }

        Some(Token::Return) => {
            if !inside_function {
                return Err("Return outside function".to_string());
            }

            parse_return(tokens, position)
        }

        Some(Token::Identifier(_)) => {
            parse_identifier(tokens, position)
        }

        _ => {
            Err(format!(
                "Unexpected token: {:?} at position {}",
                tokens.get(*position),
                *position
            ))
        }
    }
}


// Main parser


pub fn parse(tokens: &[Token]) -> Result<(), String> {
    let mut position = 0;

    while position < tokens.len() {
        if consume(tokens, &mut position, Token::Eof) {
            if position == tokens.len() {
                return Ok(());
            }

            return Err("Unexpected tokens after EOF".to_string());
        }

        parse_statement(tokens, &mut position, false)?;
    }

    Err("Expected end of input".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::tokenize;

    fn parse_source(source: &str) -> Result<(), String> {
        parse(&tokenize(source))
    }

    #[test]
    fn rejects_missing_operand() {
        assert!(parse_source("let x = 10 + ;").is_err());
    }
    #[test]
    fn accept_declaration() {
        assert!(parse_source("let x = 10 + 20 ;").is_ok()); 
    }
    #[test]
    fn accept_function() {
        assert!(parse_source("fn f ( ) { return 1 ; }").is_ok());
    }
    #[test]
    fn rejects_return_outside_function() {
        assert!(parse_source("return ;").is_err());
    }
}
