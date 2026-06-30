use calc_language::modules::lexer::tokenize;
use calc_language::modules::parser::parse;
use calc_language::types::nodes::stmt::Stmt;

/// Full pipeline: source text -> tokens -> AST.
#[test]
fn source_to_ast() {
    let src = "a=10\nb=5*2";
    let ast = parse(&tokenize(src)).unwrap();

    assert_eq!(ast.body.len(), 2);
    match &ast.body[0] {
        Stmt::VariableDeclaration { name, .. } => assert_eq!(name, "a"),
    }

    // and it renders the `_type`-tagged JSON
    let json = ast.to_json();
    assert!(json.contains("\"_type\": \"Program\""));
    assert!(json.contains("\"_type\": \"Binary\""));
}
