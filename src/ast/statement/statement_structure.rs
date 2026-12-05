use crate::ast::AstParser;
use crate::ast::expression::find_next_expression;
use crate::ast::log::Log;
use crate::ast::parser::consume_next_token_if_type;
use crate::ast::statement::Statement;
use crate::scanner::TokenType;
use strum::IntoEnumIterator;
use strum_macros::EnumIter;

#[derive(Clone, EnumIter, Debug)]
pub (crate) enum StatementBuilder {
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
            }
            StatementBuilder::Expression => {
                let statement = find_next_expression(parser, log).map(|expression| Statement::new_expression_statement(expression));
                if statement.is_some() {
                    consume_next_token_if_type(TokenType::SemiColon, parser)?;
                }
                statement
            }
            StatementBuilder::Return => {
                consume_next_token_if_type(TokenType::Return, parser)?;

                let statement = Statement::new_return_statement(find_next_expression(parser, log));
                consume_next_token_if_type(TokenType::SemiColon, parser);
                Some(statement)
            }
        }
    }
}
