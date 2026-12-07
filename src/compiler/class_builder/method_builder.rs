use crate::ast::{AstMethod, AstScope};
use crate::compiler::class_builder::instruction;
use crate::compiler::result::{CompileResult, EMPTY_OK, wrap};
use crate::compiler::{CompilationContext, EmptyCompileResult};
use ristretto_classfile::attributes::Attribute::Code;
use ristretto_classfile::attributes::{Instruction, MaxStack};
use ristretto_classfile::{Method, MethodAccessFlags};
use crate::compiler::class_builder::class_name_qualifier::fully_resolve;

pub fn build_method(
    ast_method: &AstMethod,
    compilation_context: &mut CompilationContext,
) -> CompileResult<Method> {
    let method_access_flags =
        append_scope_flag_from(ast_method.scope(),
            append_final_flag_from(ast_method.is_final(),
                append_static_flag_from(ast_method.is_static(),
                    MethodAccessFlags::empty()
                )
            )
        );

    let main_method_code = wrap(compilation_context.constant_pool_mut().add_utf8("Code"))?;

    compilation_context.stack_mut().new_layer();
    let mut instructions: Vec<Instruction> = vec![];
    build_instructions(ast_method, compilation_context, &mut instructions)?;

    // TODO: This will break when methods have inner stack layers
    let num_fields_in_stack = compilation_context.stack_mut().count();

    compilation_context.stack_mut().drop_layer();

    let max_stack = wrap(instructions.max_stack(&compilation_context.constant_pool()))?;

    // TODO: multiple method arguments. Currently, only main() is supported, with `args` parameter
    let num_method_arguments: u16 = 1;

    Ok(Method {
        access_flags: method_access_flags,
        name_index: wrap(compilation_context.constant_pool_mut().add_utf8(ast_method.name()))?,
        descriptor_index: wrap(compilation_context.constant_pool_mut().add_utf8(method_parameters_str(ast_method)))?,
        attributes: vec![Code {
            name_index: main_method_code,
            max_stack,
            max_locals: num_method_arguments + num_fields_in_stack,
            code: instructions,
            exception_table: vec![],
            attributes: vec![],
        }],
    })
}

fn build_instructions(method: &AstMethod, compilation_context: &mut CompilationContext, instructions: &mut Vec<Instruction>) -> EmptyCompileResult {
    for statement in method.statements() {
        instruction::append_instructions_from_statement(statement, compilation_context, instructions)?;

        compilation_context.clear_scoped_object();
    }
    if method.return_type() == "void" {
        instructions.push(Instruction::Return);
    }

    EMPTY_OK
}

fn append_scope_flag_from(
    scope: AstScope,
    method_access_flags: MethodAccessFlags,
) -> MethodAccessFlags {
    match scope {
        AstScope::Public => method_access_flags | MethodAccessFlags::PUBLIC,
        AstScope::Protected => method_access_flags | MethodAccessFlags::PROTECTED,
        AstScope::Private => method_access_flags | MethodAccessFlags::PRIVATE,
        AstScope::Default => method_access_flags,
    }
}

fn append_static_flag_from(
    is_static: bool,
    method_access_flags: MethodAccessFlags,
) -> MethodAccessFlags {
    if is_static {
        method_access_flags | MethodAccessFlags::STATIC
    } else {
        method_access_flags
    }
}

fn append_final_flag_from(
    is_final: bool,
    method_access_flags: MethodAccessFlags,
) -> MethodAccessFlags {
    if is_final {
        method_access_flags | MethodAccessFlags::FINAL
    } else {
        method_access_flags
    }
}

fn method_parameters_str(ast_method: &AstMethod) -> String {
    let mut result = String::new();

    result.push('(');

    for parameter in ast_method.parameters() {
        parameter_str(parameter.param_type(), parameter.is_array(), &mut result);
    }

    result.push(')');
    parameter_str(ast_method.return_type(), ast_method.return_type_is_array(), &mut result);
    result
}

fn parameter_str(param_type: &str, is_array: bool, result: &mut String) {
    if is_array {
        result.push('[');
    }
    parameter_str_after_array_resolution(param_type, result);
}

fn parameter_str_after_array_resolution(param_type: &str, result: &mut String) {
    match param_type {
        "bool" => result.push('Z'),
        "byte" => result.push('B'),
        "char" => result.push('C'),
        "short" => result.push('S'),
        "int" => result.push('I'),
        "long" => result.push('J'),
        "float" => result.push('F'),
        "double" => result.push('D'),
        "void" => result.push('V'),
        s => handle_non_primitive(s, result),
    }
}

fn handle_non_primitive(s: &str, result: &mut String) {
    if let Some(class) = fully_resolve(s) {
        result.push('L');
        result.push_str(class.as_str());
        result.push(';');
    }
}
