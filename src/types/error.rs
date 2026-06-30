use thiserror::Error;

#[derive(Debug, Error)]
pub enum CalcError {
    // --- Tokenize errors ---
    #[error("unexpected character {ch:?} at position {pos}")]
    UnexpectedChar { ch: char, pos: usize },

    #[error("number too large at position {pos}")]
    NumberTooLarge { pos: usize },

    // --- Parser errors ---
    #[error("empty input")]
    EmptyInput,
 
    #[error("expected {expected} at position {pos}, found {found}")]
    UnexpectedToken {
        expected: String,
        found: String,
        pos: usize,
    },

    #[error("unexpected end of input, expected {expected}")]
    UnexpectedEof { expected: String },

    #[error("unclosed parenthesis opened at position {pos}")]
    UnclosedParen { pos: usize },

    #[error("unmatched closing parenthesis at position {pos}")]
    UnmatchedParen { pos: usize },

    // --- Evaluator errors ---
    #[error("division by zero")]
    DivByZero,

    #[error("integer overflow")]
    Overflow,
}