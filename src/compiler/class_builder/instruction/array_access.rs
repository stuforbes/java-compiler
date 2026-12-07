use crate::ast::Expression;
use crate::compiler::class_builder::instruction::expression::from_expression;
use crate::compiler::result::EMPTY_OK;
use crate::compiler::{CompilationContext, EmptyCompileResult};
use ristretto_classfile::attributes::Instruction;

pub(super) fn from_array_access(
    parent: &Expression,
    index: &Expression,
    compilation_context: &mut CompilationContext,
    instructions: &mut Vec<Instruction>
) -> EmptyCompileResult {
    from_expression(parent, compilation_context, instructions)?;

    // The index is not resolved relative to the array
    compilation_context.clear_scoped_object();
    from_expression(index, compilation_context, instructions)?;
    compilation_context.clear_scoped_object();

    // TODO: primitive arrays need their own load instruction (Iaload, Baload, etc.)
    instructions.push(Instruction::Aaload);

    EMPTY_OK
}
