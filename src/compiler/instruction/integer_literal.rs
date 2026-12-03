use ristretto_classfile::attributes::Instruction;
use crate::compiler::{wrap, CompilationContext, EmptyCompileResult};
use crate::compiler::result::EMPTY_OK;

pub fn from_integer_literal(
    value: i32,
    compilation_context: &mut CompilationContext,
    instructions: &mut Vec<Instruction>
) -> EmptyCompileResult {
    let index = wrap(compilation_context.constant_pool.add_integer(value))?;

    instructions.push(Instruction::Ldc_w(index));
    EMPTY_OK
}
