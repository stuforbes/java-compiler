use ristretto_classfile::attributes::Instruction;
use crate::compiler::{CompilationContext, EmptyCompileResult};

pub(super) fn from_string_literal(
    value: &str,
    compilation_context: &mut CompilationContext,
    instructions: &mut Vec<Instruction>
) -> EmptyCompileResult {
    let index = compilation_context.constant_pool_mut().add_string(value)?;

    instructions.push(Instruction::Ldc_w(index));
    Ok(())
}
