use crate::ast::scanner::TokenType;
use std::cell::RefCell;

pub struct SyntaxErrors {
    syntax_errors: RefCell<Vec<SyntaxError>>,
}
impl SyntaxErrors {
    pub fn new() -> Self {
        Self { syntax_errors: RefCell::new(vec![]) }
    }
    
    pub fn record(&self, token_type: TokenType, line: u8, message: String) {
        self.syntax_errors.borrow_mut().push(
            SyntaxError { token_type, line, message }
        )
    }
}

#[allow(dead_code)]
pub struct SyntaxError {
    token_type: TokenType,
    line: u8,
    message: String,
}