use calc_language::modules::lexer::tokenize;

#[test]
fn tokenize_simple_expression() {
    // 1 + 2  =>  Num, Op, Num  (plus a trailing Eof)
    let tokens = tokenize("1+2");
    assert_eq!(tokens.len(), 4); // Num, Op, Num, Eof
}
