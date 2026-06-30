/// Semantic Analysis checks the meaning of the AST,
/// which includes things like:
/// - type checking
/// - variable resolution
/// - scope checking
/// - function checking
/// - language rules e.g. let is immutable
/// 

use crate::types::ast::Ast;

pub fn analyze(ast: &Ast) {
    Analyzer::new(ast).analyze_program();
}

#[derive(derive_new::new)]
struct Analyzer<'a> {
    ast: &'a Ast
}

impl <'a> Analyzer<'a> {
    fn analyze_program(&mut self) {

        return;
    }  
}