use std::collections::HashSet;

use crate::ast::{Expr, Statement};

pub fn check_program(statements: &[Statement]) -> Result<(), String> {
    let mut ids: HashSet<String> = HashSet::new();

    for statement in statements {
        if let Statement::Let { name, value } = statement {
            check_expr(value, &ids)?;
            ids.insert(name.clone());
        }
    }

    Ok(())
}

fn check_expr(expr: &Expr, ids: &HashSet<String>) -> Result<(), String> {
    match expr {
        Expr::Identifier(name) if !ids.contains(name) => Err(format!("Unknown variable {name}")),
        Expr::Number(_) | Expr::Identifier(_) => Ok(()),
        Expr::Binary { left, right, .. } => {
            check_expr(left, ids)?;
            check_expr(right, ids)
        }
        Expr::Call { arguments, .. } => {
            for argument in arguments {
                check_expr(argument, ids)?;
            }
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{lexer, parser};

    fn check_source(source: &str) -> Result<(), String> {
        let statements = parser::parse(&lexer::tokenize(source)).unwrap();
        check_program(&statements)
    }

    #[test]
    fn accepts_use_of_an_earlier_declaration() {
        assert_eq!(check_source("let x = 10 ; let y = x + 1 ;"), Ok(()));
    }

    #[test]
    fn rejects_unknown_variables_in_initializers() {
        for source in ["let y = x ;", "let x = x + 1 ;", "let y = f ( 2 * x ) ;"] {
            assert_eq!(
                check_source(source),
                Err("Unknown variable x".into()),
                "{source}"
            );
        }
    }
}
