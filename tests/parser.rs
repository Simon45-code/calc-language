use calc_language::modules::lexer::tokenize;
use calc_language::modules::parser::parse;
use calc_language::types::ast::Ast;
use calc_language::types::error::CalcError;
use calc_language::types::nodes::expr::Expr;
use calc_language::types::nodes::stmt::Stmt;
use calc_language::types::operation::OperationType;

fn parse_str(src: &str) -> Result<Ast, CalcError> {
    parse(&tokenize(src))
}

/// Pull the single expression out of a one-statement program.
fn expr_of(src: &str) -> Expr {
    let ast = parse_str(src).unwrap();
    assert_eq!(ast.body.len(), 1);
    match ast.body.into_iter().next().unwrap() {
        Stmt::VariableDeclaration { body, .. } => body,
    }
}

#[test]
fn parses_multiple_statements() {
    let ast = parse_str("a=10\na=5").unwrap();
    assert_eq!(ast.body.len(), 2);
}

#[test]
fn blank_lines_are_skipped() {
    let ast = parse_str("\n\na=1\n\n\nb=2\n").unwrap();
    assert_eq!(ast.body.len(), 2);
}

#[test]
fn multiplication_binds_tighter_than_addition() {
    // x = 1 * 2 + 3  =>  (1 * 2) + 3
    let expr = expr_of("x=1*2+3");
    let expected = Expr::Binary {
        op: OperationType::Addition,
        left: Box::new(Expr::Binary {
            op: OperationType::Multiplication,
            left: Box::new(Expr::Num { value: 1 }),
            right: Box::new(Expr::Num { value: 2 }),
        }),
        right: Box::new(Expr::Num { value: 3 }),
    };
    assert_eq!(expr, expected);
}

#[test]
fn subtraction_is_left_associative() {
    // x = 10 - 2 - 3  =>  (10 - 2) - 3
    let expr = expr_of("x=10-2-3");
    let expected = Expr::Binary {
        op: OperationType::Subtraction,
        left: Box::new(Expr::Binary {
            op: OperationType::Subtraction,
            left: Box::new(Expr::Num { value: 10 }),
            right: Box::new(Expr::Num { value: 2 }),
        }),
        right: Box::new(Expr::Num { value: 3 }),
    };
    assert_eq!(expr, expected);
}

#[test]
fn parentheses_override_precedence() {
    // x = (1 + 2) * 3  =>  (1 + 2) * 3
    let expr = expr_of("x=(1+2)*3");
    let expected = Expr::Binary {
        op: OperationType::Multiplication,
        left: Box::new(Expr::Binary {
            op: OperationType::Addition,
            left: Box::new(Expr::Num { value: 1 }),
            right: Box::new(Expr::Num { value: 2 }),
        }),
        right: Box::new(Expr::Num { value: 3 }),
    };
    assert_eq!(expr, expected);
}

#[test]
fn identifiers_are_expressions() {
    // z = x + y
    let expr = expr_of("z=x+y");
    let expected = Expr::Binary {
        op: OperationType::Addition,
        left: Box::new(Expr::Ident { name: "x".to_string() }),
        right: Box::new(Expr::Ident { name: "y".to_string() }),
    };
    assert_eq!(expr, expected);
}

#[test]
fn missing_expression_is_an_error() {
    assert!(matches!(
        parse_str("x="),
        Err(CalcError::UnexpectedEof { .. })
    ));
}

#[test]
fn missing_assign_is_an_error() {
    assert!(matches!(
        parse_str("x 5"),
        Err(CalcError::UnexpectedToken { .. })
    ));
}

#[test]
fn unclosed_paren_is_an_error() {
    assert!(matches!(
        parse_str("x=(1+2"),
        Err(CalcError::UnclosedParen { .. })
    ));
}
