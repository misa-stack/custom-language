use std::collections::{HashMap, HashSet};

use crate::ast::{Expr, Statement};

struct FunctionSignature {
    parameter_count: usize,
    returns_value: bool,
}

type Functions = HashMap<String, FunctionSignature>;

pub fn check_program(statements: &[Statement]) -> Result<(), String> {
    let mut functions = Functions::new();

    // Built-in function described in the language README.
    functions.insert(
        "print".to_string(),
        FunctionSignature {
            parameter_count: 1,
            returns_value: false,
        },
    );

    // First pass: collect signatures so forward calls and recursion work.
    for statement in statements {
        if let Statement::Function {
            name,
            parameters,
            body,
        } = statement
        {
            if functions.contains_key(name) {
                return Err(format!("Duplicate function {name}"));
            }

            let mut seen = HashSet::new();
            for parameter in parameters {
                if !seen.insert(parameter) {
                    return Err(format!(
                        "Duplicate parameter {parameter} in function {name}"
                    ));
                }
            }

            let returns_value = body
                .iter()
                .any(|statement| matches!(statement, Statement::Return(Some(_))));

            functions.insert(
                name.clone(),
                FunctionSignature {
                    parameter_count: parameters.len(),
                    returns_value,
                },
            );
        }
    }

    // Second pass: validate statements and each isolated function scope.
    let mut ids = HashSet::new();
    for statement in statements {
        match statement {
            Statement::Function {
                name,
                parameters,
                body,
            } => {
                let mut local_ids = parameters.iter().cloned().collect();
                for statement in body {
                    check_statement(statement, &mut local_ids, &functions, Some(name.as_str()))?;
                }
            }
            _ => check_statement(statement, &mut ids, &functions, None)?,
        }
    }

    Ok(())
}

fn check_statement(
    statement: &Statement,
    ids: &mut HashSet<String>,
    functions: &Functions,
    current_function: Option<&str>,
) -> Result<(), String> {
    match statement {
        Statement::Let { name, value } => {
            check_expr(value, ids, functions, true)?;
            // A declaration becomes visible only after its initializer.
            ids.insert(name.clone());
        }
        Statement::Assign { name, value } => {
            if !ids.contains(name) {
                return Err(format!("Unknown variable {name}"));
            }
            check_expr(value, ids, functions, true)?;
        }
        Statement::Call(expr) => {
            check_expr(expr, ids, functions, false)?;
        }
        Statement::Return(value) => {
            let name = current_function.ok_or_else(|| "Return outside function".to_string())?;
            let signature = functions
                .get(name)
                .ok_or_else(|| format!("Unknown function {name}"))?;

            match value {
                Some(expr) => check_expr(expr, ids, functions, true)?,
                None if signature.returns_value => {
                    return Err(format!("Function {name} must return a value"));
                }
                None => {}
            }
        }
        Statement::Function { .. } => {
            return Err("Nested functions are not supported".to_string());
        }
    }

    Ok(())
}

fn check_expr(
    expr: &Expr,
    ids: &HashSet<String>,
    functions: &Functions,
    value_required: bool,
) -> Result<(), String> {
    match expr {
        Expr::Identifier(name) if !ids.contains(name) => Err(format!("Unknown variable {name}")),
        Expr::Unary { operand, .. } => check_expr(operand, ids, functions, true),
        Expr::Number(_) | Expr::Identifier(_) => Ok(()),
        Expr::Binary { left, right, .. } => {
            check_expr(left, ids, functions, true)?;
            check_expr(right, ids, functions, true)
        }
        Expr::Call { name, arguments } => {
            for argument in arguments {
                check_expr(argument, ids, functions, true)?;
            }

            let signature = functions
                .get(name)
                .ok_or_else(|| format!("Unknown function {name}"))?;

            if arguments.len() != signature.parameter_count {
                return Err(format!(
                    "Function {name} expects {} arguments, got {}",
                    signature.parameter_count,
                    arguments.len()
                ));
            }

            if value_required && !signature.returns_value {
                return Err(format!("Function {name} does not return a value"));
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
        let tokens = lexer::tokenize(source).expect("test source should tokenize");
        let statements = parser::parse(&tokens).unwrap();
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

    #[test]
    fn accepts_parameters_and_local_assignments() {
        assert_eq!(
            check_source("fn add ( a , b ) { let x = a + b ; x = x * 2 ; return x ; }"),
            Ok(())
        );
    }

    #[test]
    fn isolates_function_scopes() {
        for source in [
            "fn f ( ) { let x = 1 ; } fn g ( ) { return x ; }",
            "fn f ( x ) { return x ; } let y = x ;",
            "let x = 1 ; fn f ( ) { return x ; }",
            "fn f ( ) { let y = x ; let x = 1 ; }",
        ] {
            assert_eq!(
                check_source(source),
                Err("Unknown variable x".into()),
                "{source}"
            );
        }

        assert_eq!(
            check_source("fn f ( x ) { return x ; } fn g ( x ) { return x ; }"),
            Ok(())
        );
    }

    #[test]
    fn rejects_invalid_assignments() {
        for source in [
            "x = 1 ;",
            "fn f ( ) { x = 1 ; }",
            "fn f ( ) { let y = 1 ; y = x ; }",
        ] {
            assert_eq!(
                check_source(source),
                Err("Unknown variable x".into()),
                "{source}"
            );
        }
    }

    #[test]
    fn supports_forward_calls_and_recursion() {
        assert_eq!(
            check_source(
                "fn main ( ) { print ( add ( 1 , 2 ) ) ; } fn add ( a , b ) { return a + b ; }"
            ),
            Ok(())
        );
        assert_eq!(check_source("fn f ( x ) { return f ( x ) ; }"), Ok(()));
    }

    #[test]
    fn rejects_unknown_functions() {
        for source in [
            "fn main ( ) { missing ( ) ; }",
            "let x = missing ( ) ;",
            "fn f ( ) { return missing ( ) ; }",
        ] {
            assert_eq!(
                check_source(source),
                Err("Unknown function missing".into()),
                "{source}"
            );
        }
    }

    #[test]
    fn validates_argument_count() {
        for (call, count) in [("f ( )", 0), ("f ( 1 , 2 )", 2)] {
            let source = format!("fn f ( x ) {{ return x ; }} {call} ;");
            assert_eq!(
                check_source(&source),
                Err(format!("Function f expects 1 arguments, got {count}"))
            );
        }
        assert_eq!(
            check_source("print ( ) ;"),
            Err("Function print expects 1 arguments, got 0".into())
        );
    }

    #[test]
    fn rejects_duplicate_functions_and_parameters() {
        assert_eq!(
            check_source("fn f ( ) { } fn f ( x ) { }"),
            Err("Duplicate function f".into())
        );
        assert_eq!(
            check_source("fn f ( x , x ) { }"),
            Err("Duplicate parameter x in function f".into())
        );
        assert_eq!(
            check_source("fn print ( x ) { }"),
            Err("Duplicate function print".into())
        );
    }

    #[test]
    fn validates_returns_and_void_calls() {
        assert_eq!(
            check_source("fn f ( ) { return ; } fn g ( ) { f ( ) ; }"),
            Ok(())
        );
        assert_eq!(
            check_source("fn f ( ) { return ; return 1 ; }"),
            Err("Function f must return a value".into())
        );
        for source in [
            "fn f ( ) { } let x = f ( ) ;",
            "fn f ( ) { } fn g ( ) { return f ( ) ; }",
            "fn f ( ) { } let x = 1 + f ( ) ;",
            "fn f ( ) { } print ( f ( ) ) ;",
            "fn f ( ) { } let x = 1 ; x = f ( ) ;",
        ] {
            assert_eq!(
                check_source(source),
                Err("Function f does not return a value".into()),
                "{source}"
            );
        }
        assert_eq!(
            check_source("let x = print ( 1 ) ;"),
            Err("Function print does not return a value".into())
        );
        assert_eq!(
            check_source("fn f ( ) { return unknown ; }"),
            Err("Unknown variable unknown".into())
        );
    }
}
