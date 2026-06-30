use serde::{Deserialize, Serialize};
use strum::IntoEnumIterator;
use strum_macros::EnumIter;

#[derive(Debug, EnumIter, Clone, PartialEq, Default, Serialize, Deserialize)]
pub enum OperationType {
    #[default]
    Addition,
    Subtraction,
    Multiplication,
    Division,
}

impl OperationType {
    pub fn character(&self) -> char {
        use OperationType::*;
        match self {
            Addition => '+',
            Subtraction => '-',
            Multiplication => '*',
            Division => '/',
        }
    }
    pub fn from_char(character: char) -> Option<OperationType> {
        for o in OperationType::iter() {
            if character == o.character() {
                return Some(o);
            }
        }
        return None;
    }

    pub fn precedence(&self) -> Option<u8> {
        use OperationType::*;
        match self {
            Addition | Subtraction => Some(0),
            Multiplication | Division => Some(1),
        }
    }
}
