use crate::types::ast::Ast;
use crate::types::error::CalcError;
use crate::types::nodes::expr::Expr;
use crate::types::nodes::stmt::Stmt;
use crate::types::token::{Token, TokenType};

pub fn parse(tokens: &[Token]) -> Result<Ast, CalcError> {
    Parser::new(tokens).parse_program()
}

const EOF: TokenType = TokenType::Eof;

struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn new(tokens: &'a [Token]) -> Self {
        Parser { tokens, pos: 0 }
    }

    // ---- token cursor ----

    /// The type of the token under the cursor (or `Eof` past the end).
    fn peek(&self) -> &TokenType {
        self.tokens.get(self.pos).map_or(&EOF, |t| &t.ty)
    }

    /// The type of the token `n` positions ahead of the cursor.
    fn peek_at(&self, n: usize) -> &TokenType {
        self.tokens.get(self.pos + n).map_or(&EOF, |t| &t.ty)
    }

    /// Source offset of the current token, for error reporting. Past the end we
    /// point at where the last token finished.
    fn current_pos(&self) -> usize {
        match self.tokens.get(self.pos) {
            Some(t) => t.start,
            None => self.tokens.last().map_or(0, |t| t.end),
        }
    }

    fn bump(&mut self) {
        if self.pos < self.tokens.len() {
            self.pos += 1;
        }
    }

    /// Consume the current token if it equals `expected`. Only meaningful for
    /// fieldless tokens (`Assign`, `RParen`, ...).
    fn eat(&mut self, expected: &TokenType) -> bool {
        if self.peek() == expected {
            self.bump();
            true
        } else {
            false
        }
    }

    fn skip_newlines(&mut self) {
        while matches!(self.peek(), TokenType::Newline) {
            self.bump();
        }
    }

    // ---- grammar ----

    fn parse_program(&mut self) -> Result<Ast, CalcError> {
        let mut body = Vec::new();

        loop {
            self.skip_newlines();
            if matches!(self.peek(), TokenType::Eof) {
                break;
            }

            body.push(self.parse_statement()?);

            // a statement must end at a newline or end of input
            match self.peek() {
                TokenType::Newline | TokenType::Eof => {}
                other => {
                    return Err(CalcError::UnexpectedToken {
                        expected: "newline or end of input".to_string(),
                        found: format!("{other:?}"),
                        pos: self.current_pos(),
                    });
                }
            }
        }

        if body.is_empty() {
            return Err(CalcError::EmptyInput);
        }
        Ok(Ast::new(body))
    }

    /// A statement is either an assignment or a bare expression:
    ///   `IDENT '=' expression`  -> variable declaration
    ///   `expression`            -> expression statement (e.g. `foo(1, 2)`)
    fn parse_statement(&mut self) -> Result<Stmt, CalcError> {
        use TokenType::*;

        // `IDENT '='` is a variable declaration. The `=` lookahead is what
        // distinguishes it from an expression that merely starts with an
        // identifier (a call, a binary op, a bare variable, ...).
        if let Ident(name) = self.peek() {
            if matches!(self.peek_at(1), Assign) {
                let name = name.clone();
                self.bump(); // IDENT
                self.bump(); // '='
                let body = self.parse_expression(0)?;
                return Ok(Stmt::VariableDeclaration { name, body });
            }
        }

        // Anything else is an expression statement.
        let expr = self.parse_expression(0)?;
        Ok(Stmt::Expression { expr })
    }

    fn parse_expression(&mut self, min_prec: u8) -> Result<Expr, CalcError> {
        let mut left = self.parse_primary()?;

        loop {
            let op = match self.peek() {
                TokenType::Op(op) => op.clone(),
                _ => break,
            };
            let Some(prec) = op.precedence() else { break };
            if prec < min_prec {
                break;
            }

            self.bump(); // consume the operator
            let right = self.parse_expression(prec + 1)?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    /// Parse a call's argument list, with the opening `(` already consumed,
    /// through the closing `)`.
    fn parse_call_args(&mut self) -> Result<Vec<Expr>, CalcError> {
        let open = self.current_pos();
        let mut args = Vec::new();

        // empty arg list: `foo()`
        if self.eat(&TokenType::RParen) {
            return Ok(args);
        }

        // NOTE: the lexer has no `Comma` token yet, so only a single argument
        // is supported. To allow `f(a, b)`, add a `Comma` variant and loop
        // here: `while self.eat(&Comma) { args.push(self.parse_expression(0)?) }`.
        args.push(self.parse_expression(0)?);

        if !self.eat(&TokenType::RParen) {
            return Err(CalcError::UnclosedParen { pos: open });
        }
        Ok(args)
    }

    /// `NUMBER | IDENT | IDENT '(' args ')' | '(' expression ')'`
    fn parse_primary(&mut self) -> Result<Expr, CalcError> {
        match self.peek() {
            TokenType::Num(value) => {
                let value = *value;
                self.bump();
                Ok(Expr::Num { value })
            }
            TokenType::Ident(name) => {
                let name = name.clone();
                self.bump();
                // `IDENT '(' ... ')'` is a call; a bare `IDENT` is a variable.
                if self.eat(&TokenType::LParen) {
                    let args = self.parse_call_args()?;
                    Ok(Expr::Call { callee: name, args })
                } else {
                    Ok(Expr::Ident { name })
                }
            }
            TokenType::LParen => {
                let open = self.current_pos();
                self.bump(); // consume '('
                let inner = self.parse_expression(0)?;
                if !self.eat(&TokenType::RParen) {
                    return Err(CalcError::UnclosedParen { pos: open });
                }
                Ok(inner)
            }
            TokenType::RParen => Err(CalcError::UnmatchedParen {
                pos: self.current_pos(),
            }),
            TokenType::Eof => Err(CalcError::UnexpectedEof {
                expected: "an expression".to_string(),
            }),
            other => Err(CalcError::UnexpectedToken {
                expected: "a number, identifier, or '('".to_string(),
                found: format!("{other:?}"),
                pos: self.current_pos(),
            }),
        }
    }
}
