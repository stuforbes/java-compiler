mod compilation_context;
mod instruction;
mod method_builder;
mod resolved_class;
mod resolver;
mod result;
mod state_stack;
mod symbol_table;

use crate::ast::{AstClass, AstMethod, AstParameter};
use crate::compiler::compilation_context::CompilationContext;
use crate::compiler::result::EMPTY_OK;
pub use crate::compiler::result::{CompileError, CompileResult, EmptyCompileResult, wrap};
use crate::compiler::symbol_table::DataType;
use crate::java::{ClassLoader, new_class_loader};
use ristretto_classfile::{ClassFile, ConstantPool, JAVA_21, Method};
use std::rc::Rc;

const DEFAULT_SUPER_CLASS: &str = "java/lang/Object";

pub(super) fn compile(class: &AstClass) -> CompileResult<ClassFile<'static>> {
    let constant_pool = ConstantPool::default();
    let class_loader = new_class_loader();
    let mut compilation_context = CompilationContext::new(constant_pool, class_loader);
    // 1st pass - build symbol table
    build_symbol_table(class, &mut compilation_context)?;

    build_class_file(class, &mut compilation_context)
}

fn build_symbol_table(class: &AstClass, compilation_context: &mut CompilationContext) -> EmptyCompileResult {
    for method in class.methods() {
        let class_loader = compilation_context.class_loader_mut();
        let return_type = map_data_type(method.return_type(), method.return_type_is_array(), class_loader);
        let parameters = map_parameters(method.parameters(), class_loader);
        compilation_context.register_method(method.name().to_string(), return_type, parameters);
    }

    EMPTY_OK
}

pub fn build_class_file(class: &AstClass, mut compilation_context: &mut CompilationContext) -> CompileResult<ClassFile<'static>> {
    let this_class = wrap(compilation_context.add_class(class.name()))?;
    let super_class = wrap(compilation_context.add_class(DEFAULT_SUPER_CLASS))?;

    compilation_context.register_this_class(class.name().to_string(), this_class);

    let methods = map_methods(class.methods(), &mut compilation_context)?;

    let class_file = ClassFile {
        version: JAVA_21,
        constant_pool: compilation_context.constant_pool().to_owned(),
        this_class,
        super_class,
        methods,
        ..Default::default()
    };
    wrap(class_file.verify())?;

    Ok(class_file)
}

fn map_methods(ast_methods: &Vec<AstMethod>, compilation_context: &mut CompilationContext) -> CompileResult<Vec<Method>> {
    let mut methods: Vec<Method> = vec![];

    for ast_method in ast_methods {
        methods.push(method_builder::from(&ast_method, compilation_context)?);
    }

    Ok(methods)
}

fn map_parameters(parameters: &Vec<AstParameter>, class_loader: &mut ClassLoader) -> Vec<DataType> {
    parameters
        .iter()
        .map(|p| map_data_type(p.param_type(), p.is_array(), class_loader))
        .collect()
}

fn map_data_type(string: &str, is_array: bool, class_loader: &mut ClassLoader) -> DataType {
    if is_array {
        DataType::Array(Rc::new(map_data_type_inner(string, class_loader)))
    } else {
        map_data_type_inner(string, class_loader)
    }
}

fn map_data_type_inner(string: &str, class_loader: &mut ClassLoader) -> DataType {
    match string {
        "bool" => DataType::BooleanPrimitive,
        "byte" => DataType::BytePrimitive,
        "char" => DataType::CharPrimitive,
        "double" => DataType::DoublePrimitive,
        "float" => DataType::FloatPrimitive,
        "int" => DataType::IntPrimitive,
        "long" => DataType::LongPrimitive,
        "short" => DataType::ShortPrimitive,
        "void" => DataType::Void,
        _ => match class_loader.load(string) {
            None => panic!("Could not load {:?}", string),
            Some(class) => DataType::Object(class.path().to_string()),
        },
    }
}

struct ObjectReference {
    // todo: can we use a reference instead?
    class_path: String,
    class_id: u16,
}
