use crate::ast::log::Log;
use crate::ast::scanner::{Token, TokenType};
use std::ops::Not;

pub struct AstParser<'src> {
    tokens: Vec<Token<'src>>,
    position: usize,
    transaction_positions: Vec<usize>,
    auto_commit: bool,
}

impl<'src> AstParser<'src> {
    pub(crate) fn for_tokens(tokens: Vec<Token<'src>>) -> Self {
        Self {
            tokens,
            position: 0,
            transaction_positions: vec![],
            auto_commit: true,
        }
    }

    pub(crate) fn consume_next_token_if_type(&mut self, expected_token_type: TokenType) -> Option<Token<'src>> {
        if self.has_more_tokens() && self.is_next_token(expected_token_type) {
            Some(self.next_token())
        } else {
            None
        }
    }

    pub(crate) fn consume_next_token_if_type_and_lexeme(&mut self, expected_token_type: TokenType, lexeme: &str) -> Option<Token<'src>> {
        if self.has_more_tokens() && self.is_next_token_and_lexeme(expected_token_type, lexeme) {
            Some(self.next_token())
        } else {
            None
        }
    }


    pub(crate) fn auto_commit(&mut self, auto_commit: bool) {
        if auto_commit && self.transaction_positions.is_empty().not() {
            panic!(
                "Turning on auto commit, but commit checkpoint depth is still {:}",
                self.transaction_positions.len()
            )
        }
        self.auto_commit = auto_commit
    }

    pub(crate) fn start_transaction(&mut self, log: &Log) {
        log.debug(format!("Starting new transaction at position {:?}: {:?}",self.position, self.tokens[self.position]).as_str());
        self.transaction_positions.push(self.position)
    }

    pub(crate) fn commit(&mut self, log: &Log) {
        self.ensure_auto_commit_disabled();
        self.transaction_positions.pop();
        if self.position == self.tokens.len() {
            println!("At end")
        } else {
            log.debug(format!("Committed transaction. Position is now {:?}: {:?}", self.position, self.tokens[self.position]).as_str());
        }
    }

    pub(crate) fn rollback(&mut self, log: &Log) {
        self.ensure_auto_commit_disabled();
        self.position = self.transaction_positions.pop().unwrap();
        log.debug(format!("Rolled transaction back. Position is now {:?}: {:?}", self.position, self.tokens[self.position]).as_str());
    }

    pub(crate) fn peek_next(&self) -> Token<'src> {
        self.tokens[self.position]
    }

    pub(crate) fn is_next_token(&self, token_type: TokenType) -> bool {
        self.peek_next().token_type() == token_type
    }

    fn is_next_token_and_lexeme(&self, token_type: TokenType, lexeme: &str) -> bool {
        let token = self.peek_next();
        token.token_type() == token_type && token.lexeme().eq(lexeme)
    }

    pub(crate) fn next_token(&mut self) -> Token<'src> {
        let i = self.position;
        self.position = i + 1;
        self.tokens[i]
    }

    pub(crate) fn has_more_tokens(&self) -> bool {
        self.position < self.tokens.len()
    }

    fn ensure_auto_commit_disabled(&mut self) {
        if self.auto_commit {
            panic!("Auto commit is enabled")
        }
    }
}
