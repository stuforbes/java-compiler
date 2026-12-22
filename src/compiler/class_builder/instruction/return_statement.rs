use crate::ast::Expression;
use crate::compiler::class_builder::instruction::expression::from_expression;
use crate::compiler::result::EMPTY_OK;
use crate::compiler::{CompilationContext, CompileError, DataType, EmptyCompileResult};
use ristretto_classfile::attributes::Instruction;

pub(super) fn from_return(
    value: &Option<Expression>,
    compilation_context: &mut CompilationContext,
    instructions: &mut Vec<Instruction>,
) -> EmptyCompileResult {
    let method_name = compilation_context.current_method_name()?;
    let method_return_type = compilation_context.current_method_return_type()?;

    match (value, method_return_type) {
        (Some(_), DataType::Void) => return Err(CompileError::UnexpectedReturnValue{ method_name: method_name.clone(), return_type: method_return_type.clone() }),
        (None, ret) if *ret != DataType::Void => return Err(CompileError::MissingReturnValue(method_name.to_string())),
        (_, _) => {},
    }

    let return_instruction = instruction_for(&method_return_type);

    if let Some(expr) = value {
        from_expression(expr, compilation_context, instructions)?;
    }
    instructions.push(return_instruction);

    compilation_context.mark_current_method_as_having_returned()?;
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
