use crate::ast::Expression;
use crate::compiler::class_builder::instruction::array_access::from_array_access;
use crate::compiler::class_builder::instruction::array_initialisation::from_array_initialisation;
use crate::compiler::class_builder::instruction::call::from_call_expression;
use crate::compiler::class_builder::instruction::integer_literal::from_integer_literal;
use crate::compiler::class_builder::instruction::object_expression::from_object_expression;
use crate::compiler::class_builder::instruction::static_identifier::from_static_identifier;
use crate::compiler::class_builder::instruction::string_literal::from_string_literal;
use crate::compiler::{CompilationContext, EmptyCompileResult};
use ristretto_classfile::attributes::Instruction;

pub(super) fn from_expression(expression: &Expression, compilation_context: &mut CompilationContext, instructions: &mut Vec<Instruction>) -> EmptyCompileResult {
    match expression {
        Expression::Call { method_name, arguments } => from_call_expression(method_name, arguments, compilation_context, instructions),
        Expression::Instantiation { .. } => todo!("Not supported instantiation"),
        Expression::ArrayInitialisation { array_type, parameters } => from_array_initialisation(array_type, parameters, compilation_context, instructions),
        Expression::StringLiteral { value } => from_string_literal(value, compilation_context, instructions),
        Expression::IntegerLiteral { value } => from_integer_literal(*value, compilation_context, instructions),
        Expression::BooleanLiteral { value } => todo!("Not supported boolean literal"),
        Expression::StaticIdentifier { name } => from_static_identifier(name, compilation_context, instructions),
        Expression::ChildIdentifier { .. } => todo!("Not supported child identifier"),
        Expression::ObjectExpression { parent, child } => from_object_expression(parent, child, compilation_context, instructions),
        Expression::Variable { .. } => todo!("Not supported variable"),
        Expression::Assignment { .. } => todo!("Not supported assignment"),
        Expression::ArrayAccess { parent, index } => from_array_access(parent, index, compilation_context, instructions),
    }
}