use ristretto_classfile::attributes::Instruction;
use crate::compiler::{wrap, CompilationContext, EmptyCompileResult};
use crate::compiler::result::EMPTY_OK;

pub(super) fn from_string_literal(
    value: &str,
    compilation_context: &mut CompilationContext,
    instructions: &mut Vec<Instruction>
) -> EmptyCompileResult {
    let index = wrap(compilation_context.constant_pool_mut().add_string(value))?;

    instructions.push(Instruction::Ldc_w(index));
    EMPTY_OK
}
