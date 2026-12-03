use crate::ast::expression_structure::{consume_next_token_if_type, find_next_expression};
use crate::ast::statement::Statement;
use crate::ast::AstParser;
use strum::IntoEnumIterator;
use strum_macros::EnumIter;
use crate::ast::log::Log;
use crate::ast::syntax_errors::SyntaxErrors;
use crate::scanner::TokenType;

#[derive(Clone, EnumIter, Debug)]
enum StatementBuilder {
    Assignment,
    Expression,
    Return,
}

impl StatementBuilder {
    pub fn next_statement_from<'src, 'ast>(parser: &mut AstParser<'src>, log: &mut Log) -> Option<Statement<'ast>>
    where
        'src: 'ast,
    {
        for statement in StatementBuilder::iter() {
            log.debug(format!("Attempting to create statement {:?}", statement).as_str());
            log.down();
            parser.start_transaction(log);
            let result = statement.optionally_get_statement_from(parser, log);
            if result.is_some() {
                log.up();
                parser.commit(log);
                return result;
            } else {
                log.up();
                parser.rollback(log);
            }
        }
        None
    }

    pub fn optionally_get_statement_from<'src, 'ast>(&self, parser: &mut AstParser<'src>, log: &mut Log) -> Option<Statement<'ast>>
    where
        'src: 'ast,
    {
        match self {
            StatementBuilder::Assignment => {
                let mut name = consume_next_token_if_type(TokenType::Identifier, parser)?;
                let mut type_def = None;
                if parser.is_next_token(TokenType::Identifier) {
                    type_def = Some(name.lexeme());
                    name = consume_next_token_if_type(TokenType::Identifier, parser)?;
                }

                consume_next_token_if_type(TokenType::Equal, parser)?;

                let statement = Statement::new_var_assignment(name.lexeme(), type_def, false, find_next_expression(parser, log));
                consume_next_token_if_type(TokenType::SemiColon, parser)?;
                Some(statement)
            },
            StatementBuilder::Expression => {
                let statement = find_next_expression(parser, log).map(|expression| Statement::new_expression_statement(expression));
                if statement.is_some() {
                    consume_next_token_if_type(TokenType::SemiColon, parser)?;
                }
                statement
            },
            StatementBuilder::Return => {
                consume_next_token_if_type(TokenType::Return, parser)?;

                let statement = Statement::new_return_statement(find_next_expression(parser, log));
                consume_next_token_if_type(TokenType::SemiColon, parser);
                Some(statement)
            }
        }
    }
}

pub fn find_next_statement<'src, 'token, 'ast>(parser: &mut AstParser<'src>, syntax_errors: &SyntaxErrors, log: &mut Log) -> Option<Statement<'ast>>
where
    'src: 'token,
    'token: 'ast,
{
    parser.auto_commit(false);

    while parser.has_more_tokens() {
        log.debug("Attempting to find next statement");
        log.down();
        parser.start_transaction(log);
        let result = StatementBuilder::next_statement_from(parser, log);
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
