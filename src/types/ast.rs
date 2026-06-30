use crate::types::nodes::stmt::Stmt;
use serde::{Deserialize, Serialize};

/// The root of the tree. A whole program is just a list of statements.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Ast {
    #[serde(rename = "_type")]
    kind: AstKind,
    pub body: Vec<Stmt>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
enum AstKind {
    #[default]
    Program,
}

impl Ast {
    pub fn new(body: Vec<Stmt>) -> Self {
        Ast {
            kind: AstKind::Program,
            body,
        }
    }

    /// Render the tree as the pretty `_type`-tagged JSON used for `index.ast`.
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("Ast is always serializable")
    }
}
