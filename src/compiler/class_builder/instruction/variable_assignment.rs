use crate::ast::Expression;
use crate::compiler::class_builder::instruction::expression::from_expression;
use crate::compiler::result::EMPTY_OK;
use crate::compiler::{CompilationContext, CompileError, EmptyCompileResult};
use ristretto_classfile::attributes::Instruction;

pub(super) fn from_variable_assignment(
    name: &str,
    var_type: Option<&str>,
    is_final: bool,
    value: &Expression,
    compilation_context: &mut CompilationContext,
    instructions: &mut Vec<Instruction>,
) -> EmptyCompileResult {

    from_expression(&value, compilation_context, instructions)?;

    match var_type {
        Some(..) => from_variable_declaration_and_assignment(name, is_final, compilation_context, instructions),
        None => from_variable_reassignment(name, compilation_context, instructions),
    }
}

fn from_variable_declaration_and_assignment(
    name: &str,
    is_final: bool,
    compilation_context: &mut CompilationContext,
    instructions: &mut Vec<Instruction>
) -> EmptyCompileResult {
    let existing_stack_entry = compilation_context.stack().find(name);

    if existing_stack_entry.is_some() {
        return Err(CompileError::VariableAlreadyDefined(name.to_string()))
    }

    let id = compilation_context.stack_mut().push(name, is_final);
    instructions.push(Instruction::Astore(id));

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
    if existing_stack_entry.unwrap().1 { 
        return Err(CompileError::AssignmentToFinalVariable(name.to_string()))
    }

    let id = existing_stack_entry.unwrap().0;
    instructions.push(Instruction::Astore(id));

    EMPTY_OK

}
