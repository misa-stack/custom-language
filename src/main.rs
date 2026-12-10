mod ast;
mod lexer;
mod parser;
mod semantic;

fn main() {
    for input in [
        "nvm bracho + 124 ;",
        "let x =    10 + 20;",
        "let x = -12310 + 20 * 124-124 ;",
        "let x = 10 + 20 * 3 ; let y = ( 10 + 20 ) * 3 ;",
    ] {
        let tokens = match lexer::tokenize(input) {
            Ok(tokens) => tokens,
            Err(error) => {
                eprintln!("Lexing error: {error:?}");
                continue;
            }
        };
        println!("\nInput: {input}");
        println!("Tokens: {tokens:#?}");
        match parser::parse(&tokens) {
            Ok(statements) => match semantic::check_program(&statements) {
                Ok(()) => println!("AST: {statements:#?}"),
                Err(error) => println!("Semantic error: {error}"),
            },
            Err(error) => println!("Syntax error: {error}"),
        }
    }
}
