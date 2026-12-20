use crate::ast::AstParser;
use crate::ast::expression::find_next_expression;
use crate::ast::log::Log;
use crate::ast::scanner::TokenType;
use crate::ast::statement::Statement;
use strum::IntoEnumIterator;
use strum_macros::EnumIter;

#[derive(Clone, EnumIter, Debug)]
pub (crate) enum StatementBuilder {
    Assignment,
    Expression,
    Reassignment,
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

    fn optionally_get_statement_from<'src, 'ast>(&self, parser: &mut AstParser<'src>, log: &mut Log) -> Option<Statement<'ast>>
    where
        'src: 'ast,
    {
        match self {
            StatementBuilder::Assignment => {
                let is_final = parser.consume_next_token_if_type(TokenType::Final).is_some();

                let type_def = parser.consume_next_token_if_type(TokenType::Identifier)?;
                let type_is_array = is_array_indicator(parser)?;
                let name = parser.consume_next_token_if_type(TokenType::Identifier)?;
                let name_is_array = is_array_indicator(parser)?;

                parser.consume_next_token_if_type(TokenType::Equal)?;

                let statement = Statement::new_var_assignment(
                    name.lexeme(),
                    Some(type_def.lexeme()),
                    is_final, type_is_array || name_is_array,
                    find_next_expression(parser, log)?
                );
                parser.consume_next_token_if_type(TokenType::SemiColon)?;
                Some(statement)
            }
            StatementBuilder::Reassignment => {
                let name = parser.consume_next_token_if_type(TokenType::Identifier)?;

                parser.consume_next_token_if_type(TokenType::Equal)?;

                let statement = Statement::new_var_assignment(name.lexeme(), None, false, false, find_next_expression(parser, log)?);
                parser.consume_next_token_if_type(TokenType::SemiColon)?;
                Some(statement)
            },
            StatementBuilder::Expression => {
                let statement = find_next_expression(parser, log).map(|expression| Statement::new_expression_statement(expression));
                if statement.is_some() {
                    parser.consume_next_token_if_type(TokenType::SemiColon)?;
                }
                statement
            }
            StatementBuilder::Return => {
                parser.consume_next_token_if_type(TokenType::Return)?;

                let statement = Statement::new_return_statement(find_next_expression(parser, log));
                parser.consume_next_token_if_type(TokenType::SemiColon)?;
                Some(statement)
            }
        }
    }
}

fn is_array_indicator(parser: &mut AstParser) -> Option<bool> {
    if parser.is_next_token(TokenType::LeftSquareBracket) {
        parser.consume_next_token_if_type(TokenType::LeftSquareBracket)?;
        parser.consume_next_token_if_type(TokenType::RightSquareBracket)?;
        Some(true)
    } else {
        Some(false)
    }
}
