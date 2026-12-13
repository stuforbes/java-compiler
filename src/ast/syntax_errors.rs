use crate::ast::scanner::TokenType;
use std::cell::RefCell;

pub(super) struct SyntaxErrors {
    syntax_errors: RefCell<Vec<SyntaxError>>,
}
impl SyntaxErrors {
    pub(super) fn new() -> Self {
        Self { syntax_errors: RefCell::new(vec![]) }
    }
    
    pub(super) fn record(&self, token: String, line: u8, message: String) {
        self.syntax_errors.borrow_mut().push(
            SyntaxError { token, line, message }
        )
    }

    pub(super) fn errors(self) -> Vec<SyntaxError> {
        self.syntax_errors.into_inner()
    }
}

#[allow(dead_code)]
#[derive(Debug, PartialEq)]
pub struct SyntaxError {
    token: String,
    line: u8,
    message: String,
}

impl SyntaxError {
    pub fn token(&self) -> &str {
        self.token.as_str()
    }

    pub fn line(&self) -> u8 {
        self.line
    }

    pub fn message(&self) -> &str {
        self.message.as_str()
    }
}