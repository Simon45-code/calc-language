use crate::types::operation::OperationType;
use serde::{Deserialize, Serialize};

/// Anything that evaluates to a value.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "_type")]
pub enum Expr {
    /// An integer literal: `42`.
    Num { value: i64 },
    /// A reference to a variable: `x`.
    Ident { name: String },
    /// A binary operation: `left op right`.
    Binary {
        op: OperationType,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Call { callee: String, args: Vec<Expr> },
    // ---- future ----
    // Unary { op: UnaryOp, operand: Box<Expr> },
}
