use crate::ast::Expression;
use crate::compiler::class_builder::instruction::expression::from_expression;
use crate::compiler::class_builder::instruction::integer_literal::from_integer_literal;
use crate::compiler::result::EMPTY_OK;
use crate::compiler::{CompilationContext, CompileError, CompileResult, EmptyCompileResult, wrap};
use ristretto_classfile::attributes::{ArrayType, Instruction};

pub(super) fn from_array_initialisation(
    array_type: &str,
    parameters: &Vec<Expression>,
    compilation_context: &mut CompilationContext,
    instructions: &mut Vec<Instruction>
) -> EmptyCompileResult {
    let (new_array, store) = array_instructions_for(array_type, compilation_context)?;

    let length = i32::try_from(parameters.len()).expect("Array initialiser has too many elements");
    from_integer_literal(length, compilation_context, instructions)?;
    instructions.push(new_array);

    for (index, parameter) in parameters.iter().enumerate() {
        // Keep a reference to the array on the stack, as the store consumes one
        instructions.push(Instruction::Dup);
        from_integer_literal(index as i32, compilation_context, instructions)?;

        compilation_context.clear_scoped_object();
        from_expression(parameter, compilation_context, instructions)?;
        compilation_context.clear_scoped_object();

        instructions.push(store.clone());
    }

    EMPTY_OK
}

fn array_instructions_for(array_type: &str, compilation_context: &mut CompilationContext) -> CompileResult<(Instruction, Instruction)> {
    let instructions = match array_type {
        "boolean" => (Instruction::Newarray(ArrayType::Boolean), Instruction::Bastore),
        "byte" => (Instruction::Newarray(ArrayType::Byte), Instruction::Bastore),
        "char" => (Instruction::Newarray(ArrayType::Char), Instruction::Castore),
        "short" => (Instruction::Newarray(ArrayType::Short), Instruction::Sastore),
        "int" => (Instruction::Newarray(ArrayType::Int), Instruction::Iastore),
        "long" => (Instruction::Newarray(ArrayType::Long), Instruction::Lastore),
        "float" => (Instruction::Newarray(ArrayType::Float), Instruction::Fastore),
        "double" => (Instruction::Newarray(ArrayType::Double), Instruction::Dastore),
        class_name => {
            let full_name = compilation_context
                .class_loader_mut()
                .load(class_name)
                .map(|class| class.full_name())
                .ok_or_else(|| CompileError::UnknownClass(class_name.to_string()))?;

            let class_id = wrap(compilation_context.constant_pool_mut().add_class(&full_name))?;
            (Instruction::Anewarray(class_id), Instruction::Aastore)
        }
    };
    Ok(instructions)
}
