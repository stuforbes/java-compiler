use crate::ast::expression::Expression;
use crate::ast::parser::AstParser;
use crate::scanner::{Literal, Token, TokenType};
use std::ops::Not;
use strum::IntoEnumIterator;
use strum_macros::EnumIter;
use crate::ast::log::Log;

#[derive(Clone, EnumIter, PartialEq, Debug)]
enum ExpressionStructure {
    ArrayAccess,
    ObjectExpression,
    Call,
    ArrayInitialisation,
    Instantiation,
    Identifier,
    StringLiteral,
    IntegerLiteral,
}

impl ExpressionStructure {
    pub fn next_expression_from_parser<'src, 'ast>(parser: &mut AstParser<'src>, log: &mut Log) -> Option<Expression<'ast>>
    where
        'src: 'ast,
    {
        for expression_structure in ExpressionStructure::iter() {
            log.debug(format!("\t\tAttempting to create expression {:?}", expression_structure).as_str());
            parser.start_transaction(log);
            log.down();
            let result = expression_structure.optionally_get_expression_from(parser, log);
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

    fn next_expression_from_parser_within_range<'src, 'ast>(
        parser: &mut AstParser<'src>,
        within: Vec<ExpressionStructure>,
        log: &mut Log,
    ) -> Option<Expression<'ast>>
    where
        'src: 'ast,
    {
        for expression_structure in within {
            log.debug(format!("Attempting to create expression {:?} within", expression_structure).as_str());
            parser.start_transaction(log);
            let result = expression_structure.optionally_get_expression_from(parser, log);
            if result.is_some() {
                parser.commit(log);
                return result;
            } else {
                parser.rollback(log);
            }
        }
        None
    }

    fn next_expression_from_parser_excluding<'src, 'ast>(
        parser: &mut AstParser<'src>,
        excluding: ExpressionStructure,
        log: &mut Log,
    ) -> Option<Expression<'ast>>
    where
        'src: 'ast,
    {
        for expression_structure in ExpressionStructure::iter() {
            if expression_structure != excluding {
                log.debug(format!("Attempting to create expression {:?} excluding", expression_structure).as_str());
                parser.start_transaction(log);
                let result = expression_structure.optionally_get_expression_from(parser, log);
                if result.is_some() {
                    parser.commit(log);
                    return result;
                } else {
                    parser.rollback(log);
                }
            }
        }
        None
    }

    pub fn optionally_get_expression_from<'src, 'ast>(&self, parser: &mut AstParser<'src>, log: &mut Log) -> Option<Expression<'ast>>
    where
        'src: 'ast,
    {
        match self {
            ExpressionStructure::ObjectExpression => {
                let parent = ExpressionStructure::next_expression_from_parser_within_range(
                    parser,
                    vec![ExpressionStructure::Identifier, ExpressionStructure::Call],
                    log,
                )?;
                consume_next_token_if_type(TokenType::Dot, parser)?;

                let child = ExpressionStructure::next_expression_from_parser(parser, log)?;
                Some(Expression::new_object_expression(parent, child))
            }
            ExpressionStructure::ArrayAccess => {
                let parent = ExpressionStructure::next_expression_from_parser_excluding(parser, ExpressionStructure::ArrayAccess, log)?;
                consume_next_token_if_type(TokenType::LeftSquareBracket, parser);

                let index = ExpressionStructure::next_expression_from_parser(parser, log)?;
                consume_next_token_if_type(TokenType::RightSquareBracket, parser)?;

                Some(Expression::new_array_access(parent, index))
            }
            ExpressionStructure::Call => {
                let method_name = consume_next_token_if_type(TokenType::Identifier, parser)?;
                consume_next_token_if_type(TokenType::LeftParen, parser)?;

                let mut args = vec![];
                while parser.is_next_token(TokenType::RightParen).not() {
                    args.push(ExpressionStructure::next_expression_from_parser(parser, log)?);

                    if parser.is_next_token(TokenType::Comma) {
                        consume_next_token_if_type(TokenType::Comma, parser)?;
                    }
                }
                consume_next_token_if_type(TokenType::RightParen, parser)?;

                Some(Expression::new_call(method_name.lexeme(), args))
            }
            ExpressionStructure::ArrayInitialisation => {
                consume_next_token_if_type_and_lexeme(TokenType::Identifier, "new", parser)?;

                let array_type = consume_next_token_if_type(TokenType::Identifier, parser)?;
                consume_next_token_if_type(TokenType::LeftSquareBracket, parser)?;
                consume_next_token_if_type(TokenType::RightSquareBracket, parser)?;
                consume_next_token_if_type(TokenType::LeftBrace, parser)?;

                let mut parameters = vec![];
                while parser.is_next_token(TokenType::RightBrace).not() {
                    parameters.push(ExpressionStructure::next_expression_from_parser(parser, log)?);

                    if parser.is_next_token(TokenType::Comma) {
                        consume_next_token_if_type(TokenType::Comma, parser)?;
                    }
                }
                consume_next_token_if_type(TokenType::RightBrace, parser)?;

                Some(Expression::new_array_initialisation(array_type.lexeme(), parameters))
            }
            ExpressionStructure::Instantiation => {
                consume_next_token_if_type_and_lexeme(TokenType::Identifier, "new", parser)?;

                let class_name = consume_next_token_if_type(TokenType::Identifier, parser)?;
                consume_next_token_if_type(TokenType::LeftParen, parser)?;

                let mut args = vec![];
                while parser.is_next_token(TokenType::RightParen).not() {
                    args.push(ExpressionStructure::next_expression_from_parser(parser, log)?);

                    if parser.is_next_token(TokenType::Comma) {
                        consume_next_token_if_type(TokenType::Comma, parser)?;
                    }
                }
                consume_next_token_if_type(TokenType::RightParen, parser)?;

                Some(Expression::new_instantiation(class_name.lexeme(), args))

            }
            ExpressionStructure::Identifier => {
                let identifier = consume_next_token_if_type(TokenType::Identifier, parser)?;
                Some(Expression::new_static_identifier(identifier.lexeme()))
            }
            ExpressionStructure::StringLiteral => {
                let token = consume_next_token_if_type(TokenType::String, parser)?;
                string_value_from(token.literal()).map(|string| {
                    Expression::new_string_literal(string)
                })
            }
            ExpressionStructure::IntegerLiteral => {
                let token = consume_next_token_if_type(TokenType::Integer, parser)?;
                int_value_from(token.literal()).map(|int| {
                    Expression::new_integer_literal(int)
                })
            }
        }
    }
}

pub fn find_next_expression<'src, 'ast>(parser: &mut AstParser<'src>, log: &mut Log) -> Option<Expression<'ast>>
where
    'src: 'ast,
{
    ExpressionStructure::next_expression_from_parser(parser, log)
}

pub fn consume_next_token_if_type<'src>(expected_token_type: TokenType, parser: &mut AstParser<'src>) -> Option<Token<'src>> {
    if parser.has_more_tokens() && parser.is_next_token(expected_token_type) {
        Some(parser.next_token())
    } else {
        None
    }
}

pub fn consume_next_token_if_type_and_lexeme<'src>(expected_token_type: TokenType, lexeme: &str, parser: &mut AstParser<'src>) -> Option<Token<'src>> {
    if parser.has_more_tokens() && parser.is_next_token_and_lexeme(expected_token_type, lexeme) {
        Some(parser.next_token())
    } else {
        None
    }
}


fn string_value_from<'ast>(literal: &Literal<'ast>) -> Option<&'ast str> {
    match literal {
        Literal::String(s) => Some(s),
        _ => None
    }
}

fn int_value_from(literal: &Literal) -> Option<i32> {
    match literal {
        Literal::Integer(i) => Some(*i),
        _ => None
    }
}

