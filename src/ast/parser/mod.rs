mod parser;

pub(super) use parser::AstParser;
use crate::scanner::{Token, TokenType};

#[must_use]
pub(super) fn consume_next_token_if_type<'src>(expected_token_type: TokenType, parser: &mut AstParser<'src>) -> Option<Token<'src>> {
    if parser.has_more_tokens() && parser.is_next_token(expected_token_type) {
        Some(parser.next_token())
    } else {
        None
    }
}

#[must_use]
pub(super) fn consume_next_token_if_type_and_lexeme<'src>(expected_token_type: TokenType, lexeme: &str, parser: &mut AstParser<'src>) -> Option<Token<'src>> {
    if parser.has_more_tokens() && parser.is_next_token_and_lexeme(expected_token_type, lexeme) {
        Some(parser.next_token())
    } else {
        None
    }
}
