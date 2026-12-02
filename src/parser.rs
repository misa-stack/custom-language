use crate::lexer::Token;

fn parse_expression(
    tokens: &[Token],
    position: &mut usize,
) -> Result<(), String> {
    // Check the first number
    if !matches!(tokens.get(*position), Some(Token::Number(_))) {
        return Err("Expected number".to_string());
    }

    *position += 1;

    // Check following operators and numbers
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

        if !matches!(tokens.get(*position), Some(Token::Number(_))) {
            return Err("Expected number after operator".to_string());
        }

        *position += 1;
    }

    Ok(())
}

pub fn parse(tokens: &[Token]) -> Result<(), String> {
    let mut position = 0;

    while position < tokens.len() {
        match &tokens[position] {
            Token::Let => {
                position += 1;

                // Check variable name
                if !matches!(
                    tokens.get(position),
                    Some(Token::Identifier(_))
                ) {
                    return Err("Expected identifier".to_string());
                }

                position += 1;

                // Check assignment operator
                if !matches!(tokens.get(position), Some(Token::Equal)) {
                    return Err("Expected '='".to_string());
                }

                position += 1;

                // Validate mathematical expression
                parse_expression(tokens, &mut position)?;

                // Check end of statement
                if !matches!(tokens.get(position), Some(Token::Semicolon)) {
                    return Err("Expected ';'".to_string());
                }

                position += 1;
            }

            Token::Eof => return Ok(()),

            _ => {
                return Err(format!(
                    "Unexpected token: {:?} at position {}",
                    tokens[position],
                    position
                ));
            }
        }
    }

    Err("Expected end of input".to_string())
}
