use crate::ast::Expression;
use crate::compiler::class_builder::instruction::expression::from_expression;
use crate::compiler::result::EMPTY_OK;
use crate::compiler::{CompilationContext, CompileError, EmptyCompileResult};
use ristretto_classfile::attributes::Instruction;
use crate::compiler::class_builder::local_variable::store_local;
use crate::compiler::data_type::map_data_type;

pub(super) fn from_variable_assignment(
    name: &str,
    var_type: Option<&str>,
    is_final: bool,
    value: &Expression,
    compilation_context: &mut CompilationContext,
    instructions: &mut Vec<Instruction>,
) -> EmptyCompileResult {

    from_expression(&value, compilation_context, instructions)?;

    // TODO: support array variable declarations
    let is_array = false;

    match var_type {
        Some(v) => from_variable_declaration_and_assignment(name, v, is_array, is_final, compilation_context, instructions),
        None => from_variable_reassignment(name, compilation_context, instructions),
    }
}

fn from_variable_declaration_and_assignment(
    name: &str,
    var_type: &str,
    is_array: bool,
    is_final: bool,
    compilation_context: &mut CompilationContext,
    instructions: &mut Vec<Instruction>
) -> EmptyCompileResult {
    let existing_stack_entry = compilation_context.stack().find(name);

    if existing_stack_entry.is_some() {
        return Err(CompileError::VariableAlreadyDefined(name.to_string()))
    }

    let data_type = map_data_type(var_type, is_array, compilation_context.class_loader_mut())?;
    let id = compilation_context.stack_mut().push(name, is_final, data_type.clone());
    instructions.push(store_local(id, &data_type)?);

    EMPTY_OK
}

fn from_variable_reassignment(
    name: &str,
    compilation_context: &mut CompilationContext,
    instructions: &mut Vec<Instruction>
) -> EmptyCompileResult {

    let existing_stack_entry = compilation_context.stack().find(name);

    if existing_stack_entry.is_none() {
        return Err(CompileError::UnknownVariable(name.to_string()))
    }

    let (id, data_type, is_final) = existing_stack_entry.unwrap();
    if is_final {
        return Err(CompileError::AssignmentToFinalVariable(name.to_string()))
    }

    instructions.push(store_local(id, &data_type)?);

    EMPTY_OK
}
