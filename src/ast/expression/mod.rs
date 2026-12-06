
mod expression;
mod expression_structure;

pub(super) use expression::Expression;
use expression_structure::ExpressionStructure;
use crate::ast::log::Log;
use crate::ast::parser::AstParser;

pub(super) fn find_next_expression<'src, 'ast>(parser: &mut AstParser<'src>, log: &mut Log) -> Option<Expression<'ast>>
where
    'src: 'ast,
{
    ExpressionStructure::next_expression_from_parser(parser, log)
}
