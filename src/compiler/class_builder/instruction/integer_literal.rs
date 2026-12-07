use ristretto_classfile::attributes::Instruction;
use crate::compiler::{wrap, CompilationContext, CompileResult, EmptyCompileResult};
use crate::compiler::result::EMPTY_OK;

pub(super) fn from_integer_literal(
    value: i32,
    compilation_context: &mut CompilationContext,
    instructions: &mut Vec<Instruction>
) -> EmptyCompileResult {
    let instruction = match value {
        -1 => Instruction::Iconst_m1,
        0 => Instruction::Iconst_0,
        1 => Instruction::Iconst_1,
        2 => Instruction::Iconst_2,
        3 => Instruction::Iconst_3,
        4 => Instruction::Iconst_4,
        5 => Instruction::Iconst_5,
        _ => {
            if let Ok(byte) = i8::try_from(value) {
                Instruction::Bipush(byte)
            } else if let Ok(short) = i16::try_from(value) {
                Instruction::Sipush(short)
            } else {
                load_from_constant_pool(value, compilation_context)?
            }
        }
    };

    instructions.push(instruction);
    EMPTY_OK
}

fn load_from_constant_pool(value: i32, compilation_context: &mut CompilationContext) -> CompileResult<Instruction> {
    let index = wrap(compilation_context.constant_pool_mut().add_integer(value))?;

    Ok(match u8::try_from(index) {
        Ok(narrow_index) => Instruction::Ldc(narrow_index),
        Err(_) => Instruction::Ldc_w(index),
    })
}
