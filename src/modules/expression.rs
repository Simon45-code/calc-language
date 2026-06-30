use crate::modules::parser::{parse};
use crate::modules::lexer::{tokenize};

/* 
pub fn evaluate_expression(expression: String) -> Option<i64> {
    let tokens = tokenize(&expression.to_string());

    for token in &tokens {
        println!("{:#?}", token)
    }

    let node = parse(&tokens);
    println!("{:#?}", node);

    match node {
        Some(n) => {
            let answer = evaluate_node(&n);
            return Some(answer);
        }
        None => None,
    } 
}
*/