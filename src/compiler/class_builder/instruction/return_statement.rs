use crate::ast::Expression;
use crate::compiler::class_builder::instruction::expression::from_expression;
use crate::compiler::result::EMPTY_OK;
use crate::compiler::{CompilationContext, CompileError, DataType, EmptyCompileResult};
use ristretto_classfile::attributes::Instruction;
use std::ops::Not;

pub(super) fn from_return(
    value: &Option<Expression>,
    compilation_context: &mut CompilationContext,
    instructions: &mut Vec<Instruction>,
) -> EmptyCompileResult {
    if compilation_context.has_scoped_method().not() {
        return Err(CompileError::IllegalMethodStack);
    }

    if value.is_some() && compilation_context.scoped_method_return_type()? == &DataType::Void {
        return Err(CompileError::UnexpectedReturnValue("aMethod".to_string()));
    }
    if value.is_none() && compilation_context.scoped_method_return_type()? != &DataType::Void {
        return Err(CompileError::MissingReturnValue("aMethod".to_string()))
    }

    if let Some(expr) = value {
        from_expression(expr, compilation_context, instructions)?;
        instructions.push(instruction_for(compilation_context.scoped_method_return_type()?));
    } else {
        instructions.push(Instruction::Return);
    }
    EMPTY_OK
}

fn instruction_for(data_type: &DataType) -> Instruction {
    match data_type {
        DataType::BooleanPrimitive | DataType::BytePrimitive | DataType::CharPrimitive | DataType::IntPrimitive | DataType::ShortPrimitive => {
            Instruction::Ireturn
        }
        DataType::DoublePrimitive => Instruction::Dreturn,
        DataType::FloatPrimitive => Instruction::Freturn,
        DataType::LongPrimitive => Instruction::Lreturn,
        DataType::Object(_) | DataType::Array(_) => Instruction::Areturn,
        DataType::Void => Instruction::Return,
    }
}
