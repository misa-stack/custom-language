mod ast;
mod lexer;
mod parser;

fn main() {
    let mut input = "nvm bracho + 124 ;";

    let mut tokens = lexer::tokenize(input);

    println!("{:#?}", tokens);
    match parser::parse(&tokens) {
    Ok(()) => println!("Valid syntax"),
    Err(error) => println!("Syntax error: {}", error),
}

tokens.clear();
    tokens.clear();
    input = "let x =    10 + 20 ;";

    tokens = lexer::tokenize(input);

    println!("{:#?}", tokens);
    match parser::parse(&tokens) {
    Ok(()) => println!("Valid syntax"),
    Err(error) => println!("Syntax error: {}", error),
}

tokens.clear();
    tokens.clear();
    input = "let x = -12310 + 20 * 124 - 124 ;";

    tokens = lexer::tokenize(input);


    println!("{:#?}", tokens);
match parser::parse(&tokens) {
    Ok(()) => println!("Valid syntax"),
    Err(error) => println!("Syntax error: {}", error),
}

tokens.clear();
}
