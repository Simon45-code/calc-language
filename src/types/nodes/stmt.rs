use crate::types::{nodes::expr::{self, Expr}, paramter::Paramter};
use serde::{Deserialize, Serialize};
use crate::types::paramter;

/// A top-level action, that does something rather than producing a value.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "_type")]
pub enum Stmt {
    /// `x = <expr>`
    VariableDeclaration { name: String, body: Expr },
    // -- future --
   // FunctionDeclaration { name: String, paramters: Vec<Paramter>, body: Vec<Stmt> }
   Expression { expr: Expr },
}
