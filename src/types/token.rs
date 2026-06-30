use crate::types::operation::OperationType;
use regex::Regex;
use strum_macros::EnumIter;

#[derive(Clone, Debug, derive_new::new)]
pub struct Token {
    pub ty: TokenType,
    pub start: usize,
    pub end: usize
}

#[derive(Debug, Clone, EnumIter, PartialEq)]
pub enum TokenType {
    // ---- Identifiers ----
    Ident(String),
    // ---- Operators: arithemtic ----
    Num(i64),
    Op(OperationType),
    LParen,
    RParen,
    Newline,
    // ---- Operators: assignment ----
    Assign,
    // ---- End of input ----
    Eof,
}

impl TokenType {
    pub fn pattern(&self) -> &'static str {
        use TokenType::*;
        match self {
            Ident(_) => r"[a-zA-Z][a-zA-Z0-9]*",
            Num(_) => r"\d+(\.\d+)?",
            Op(_) => r"[+\-*/]",
            LParen => r"\(",
            RParen => r"\)",
            Newline => r"\n",
            Assign => r"=",
            Eof => r"$"
        }
    }
    pub fn regex_pattern(&self) -> Regex {
        return Regex::new(self.pattern()).unwrap();
    }
}
