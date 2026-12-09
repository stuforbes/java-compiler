use crate::ast::Expression;
use crate::compiler::class_builder::instruction::expression::from_expression;
use crate::compiler::result::EMPTY_OK;
use crate::compiler::{CompilationContext, EmptyCompileResult};
use ristretto_classfile::attributes::Instruction;

pub(super) fn from_variable_assignment(
    name: &str,
    _var_type: Option<&str>,
    _is_final: bool,
    value: &Expression,
    compilation_context: &mut CompilationContext,
    instructions: &mut Vec<Instruction>,
) -> EmptyCompileResult {
    from_expression(&value, compilation_context, instructions)?;

    let id = compilation_context.stack_mut().push(name);
    instructions.push(Instruction::Astore(id));

    EMPTY_OK
}
