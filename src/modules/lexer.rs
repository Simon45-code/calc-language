use crate::types::operation::OperationType;
use crate::types::token::{Token, TokenType};
use strum::IntoEnumIterator;

// x = 12 + 5 * 2 = [Ident(x), Assign, Number(12), Op(+), Number(5), Op(*), Number(2)]
//
pub fn tokenize(input: &str) -> Vec<Token> {
    let mut tokens = Vec::<Token>::new();

    for ty in TokenType::iter() {
        for m in ty.regex_pattern().find_iter(input) {
           // println!("{:?} {:?}", m, &ty);
            use TokenType::*;
            let t = match ty {
                Num(_) => Num(m.as_str().parse().unwrap()),
                Op(_) => Op(OperationType::from_char(m.as_str().chars().next().unwrap()).unwrap()),
                Ident(_) => Ident(m.as_str().to_string()),
                Assign | LParen | RParen | Newline | Eof => ty.clone(),
            };
            tokens.push(Token::new(t, m.start(), m.end()));
        }
    }
    
    tokens.sort_by_key(|t| t.start);
    return tokens;

    /*
    let mut tokens = Vec::<TokenType>::new();
    let mut pos = 0;

    while pos < input.len() {
        let rest = &input[pos..];
         if let Some(m) = r"^[ \t]+".find(rest) {
            pos += m;
            continue;
        }
        for t in TokenType::iter() {
            use TokenType::*;
            if let Some(m) = t.regex_pattern().find(rest) {
                let token = match &t {
                    Num(_) => Num(m.as_str().parse().unwrap()),
                    Op(_) => {
                        Op(OperationType::from_char(m.as_str().chars().next().unwrap()).unwrap())
                    }
                    Ident(_) => Ident(m.as_str().to_string()),
                    Assign | LParen | RParen | Newline | Eof => t,
                };
                tokens.push(token);
                pos += m.end();
                println!("Start: {} - End: {} - New Pos: {}", m.start(), m.end(), pos);
                break;
            }
        }
    }
    return tokens;
    */
}
