use calc_language::types::ast::Ast;
use calc_language::types::nodes::expr::Expr;
use calc_language::types::nodes::stmt::Stmt;
use calc_language::types::operation::OperationType;

/// `x = 1 * 2 + 3` serializes to the `_type`-tagged JSON and round-trips back
/// to an identical tree.
#[test]
fn serializes_to_type_tagged_json() {
    let ast = Ast::new(vec![Stmt::VariableDeclaration {
        name: "x".to_string(),
        body: Expr::Binary {
            op: OperationType::Addition,
            left: Box::new(Expr::Binary {
                op: OperationType::Multiplication,
                left: Box::new(Expr::Num { value: 1 }),
                right: Box::new(Expr::Num { value: 2 }),
            }),
            right: Box::new(Expr::Num { value: 3 }),
        },
    }]);

    let json = ast.to_json();

    let parsed: Ast = serde_json::from_str(&json).unwrap();
    assert_eq!(ast.body, parsed.body);
    assert!(json.contains("\"_type\": \"Program\""));
    assert!(json.contains("\"_type\": \"VariableDeclaration\""));
    assert!(json.contains("\"op\": \"Addition\""));
}
