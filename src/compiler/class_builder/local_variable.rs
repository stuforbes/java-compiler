use ristretto_classfile::attributes::Instruction;
use crate::compiler::{CompileError, CompileResult, DataType};

pub(super) fn load_local(slot: u8, data_type: &DataType) -> CompileResult<Instruction> {
    match data_type {
        DataType::BooleanPrimitive
        | DataType::BytePrimitive
        | DataType::CharPrimitive
        | DataType::IntPrimitive
        | DataType::ShortPrimitive => Ok(Instruction::Iload(slot)),
        DataType::DoublePrimitive => Ok(Instruction::Dload(slot)),
        DataType::FloatPrimitive => Ok(Instruction::Fload(slot)),
        DataType::LongPrimitive => Ok(Instruction::Lload(slot)),
        DataType::Object(_)
        | DataType::Array(_) => Ok(Instruction::Aload(slot)),
        DataType::Void => Err(CompileError::VoidAssignment)
    }
}

pub(super) fn store_local(slot: u8, data_type: &DataType) -> CompileResult<Instruction> {
    match data_type {
        DataType::BooleanPrimitive
        | DataType::BytePrimitive
        | DataType::CharPrimitive
        | DataType::IntPrimitive
        | DataType::ShortPrimitive => Ok(Instruction::Istore(slot)),
        DataType::DoublePrimitive => Ok(Instruction::Dstore(slot)),
        DataType::FloatPrimitive => Ok(Instruction::Fstore(slot)),
        DataType::LongPrimitive => Ok(Instruction::Lstore(slot)),
        DataType::Object(_)
        | DataType::Array(_) => Ok(Instruction::Astore(slot)),
        DataType::Void => Err(CompileError::VoidAssignment),
    }
}