use crate::ast::{AstMethod, AstScope};
use crate::compiler::class_builder::instruction;
use crate::compiler::result::{CompileResult, EMPTY_OK, wrap};
use crate::compiler::{CompilationContext, CompileError, DataType, EmptyCompileResult};
use ristretto_classfile::attributes::Attribute::Code;
use ristretto_classfile::attributes::{Instruction, MaxStack};
use ristretto_classfile::{Method, MethodAccessFlags};
use crate::compiler::data_type::map_data_type;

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

    compilation_context.register_current_method(&ast_method.name().to_string(), ast_method.is_static())?;
    compilation_context.stack_mut().new_layer();

    if !ast_method.is_static() {
        let data_type = DataType::Object(compilation_context.current_class_path());
        compilation_context.stack_mut().push("this", false, data_type);
    }

    for param in ast_method.parameters() {
        let data_type = map_data_type(param.param_type(), param.is_array(), compilation_context.class_loader_mut())?;
        compilation_context.stack_mut().push(param.param_name(), false, data_type); // TODO: final parameters
    }

    let mut instructions: Vec<Instruction> = vec![];
    build_instructions(ast_method, compilation_context, &mut instructions)?;

    // TODO: This will break when methods have inner stack layers
    let num_fields_in_stack = compilation_context.stack_mut().count();

    compilation_context.stack_mut().drop_layer();
    compilation_context.clear_current_method();

    let max_stack = wrap(instructions.max_stack(&compilation_context.constant_pool()))?;

    let descriptor = compilation_context
        .symbol_table()
        .method_named(&ast_method.name().to_string())
        .descriptor();

    Ok(Method {
        access_flags: method_access_flags,
        name_index: wrap(compilation_context.constant_pool_mut().add_utf8(ast_method.name()))?,
        descriptor_index: wrap(compilation_context.constant_pool_mut().add_utf8(descriptor))?,
        attributes: vec![Code {
            name_index: main_method_code,
            max_stack,
            max_locals: num_fields_in_stack as u16,
            code: instructions,
            exception_table: vec![],
            attributes: vec![],
        }],
    })
}

fn build_instructions(method: &AstMethod, compilation_context: &mut CompilationContext, instructions: &mut Vec<Instruction>) -> EmptyCompileResult {
    for statement in method.statements() {
        let has_returned = compilation_context.current_method_has_returned()?;
        if has_returned {
            return Err(CompileError::UnreachableStatement(method.name().to_string()))
        }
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
