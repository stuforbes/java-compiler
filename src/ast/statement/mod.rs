
mod statement;
mod statement_builder;
mod ast_statement_builder;

use crate::ast::log::Log;
use crate::ast::parser::AstParser;
use crate::ast::scanner::TokenType;
use crate::ast::syntax_errors::SyntaxErrors;

pub(super) use ast_statement_builder::AstStatementBuilder;
pub use statement::Statement;

pub fn find_next_statement<'src, 'token, 'ast>(parser: &mut AstParser<'src>, syntax_errors: &SyntaxErrors, log: &mut Log) -> Option<Statement<'ast>>
where
    'src: 'token,
    'token: 'ast,
{
    parser.auto_commit(false);

    while parser.has_more_tokens() && parser.peek_next().token_type() != TokenType::RightBrace {
        log.debug("Attempting to find next statement");
        log.down();
        parser.start_transaction(log);
        let result = statement_builder::StatementBuilder::next_statement_from(parser, log);
        if result.is_some() {
            log.up();
            parser.commit(log);
            return result;
        } else {
            let token = parser.next_token();

            syntax_errors.record(token.token_type(), 1, "Unexpected token".to_string());
            while parser.has_more_tokens() && parser.peek_next().token_type() != TokenType::RightBrace && parser.peek_next().token_type() != TokenType::SemiColon {
                parser.next_token();
            }
            log.up();
            parser.commit(log);
        }
    }

    parser.auto_commit(true);

    // ensure we haven't consumed any tokens in this failed attempt
    // TODO: Is this correct??
    // parser.rollback(log);
    None
}
