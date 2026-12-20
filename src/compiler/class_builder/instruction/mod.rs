mod array_access;
mod array_initialisation;
mod expression;
mod call;
mod string_literal;
mod integer_literal;
mod variable_assignment;
mod object_expression;
mod static_identifier;
mod return_statement;

use crate::ast::Statement;
use crate::compiler::class_builder::instruction::expression::from_expression;
use crate::compiler::class_builder::instruction::return_statement::from_return;
use crate::compiler::class_builder::instruction::variable_assignment::from_variable_assignment;
use crate::compiler::{CompilationContext, EmptyCompileResult};
use ristretto_classfile::attributes::Instruction;

pub(super) fn append_instructions_from_statement(statement: &Statement, compilation_context: &mut CompilationContext, instructions: &mut Vec<Instruction>) -> EmptyCompileResult {
    match statement {
        Statement::Expression { expression } => from_expression(expression, compilation_context, instructions),
        Statement::VariableAssignment { name, var_type, is_final, is_array, value } =>
            from_variable_assignment(name, *var_type, *is_final, *is_array, value, compilation_context, instructions),
        Statement::Return { value } => {
            from_return(value, compilation_context, instructions)
        }
    }
}
