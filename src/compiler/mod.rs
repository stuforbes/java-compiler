mod compilation_context;
mod instruction;
mod method_builder;
mod resolved_class;
mod resolver;
mod result;
mod state_stack;
mod symbol_table;

use crate::ast::{AstClass, AstMethod};
use crate::compiler::compilation_context::CompilationContext;
pub use crate::compiler::result::{CompileError, CompileResult, EmptyCompileResult, wrap};
use crate::compiler::symbol_table::build_symbol_table_for_class;
use crate::java::new_class_loader;
use ristretto_classfile::{ClassFile, ConstantPool, JAVA_21, Method};

const DEFAULT_SUPER_CLASS: &str = "java/lang/Object";

pub(super) fn compile(class: &AstClass) -> CompileResult<ClassFile<'static>> {
    let constant_pool = ConstantPool::default();
    let mut class_loader = new_class_loader();
    let symbol_table = build_symbol_table_for_class(class, &mut class_loader);
    let mut compilation_context = CompilationContext::new(constant_pool, class_loader, symbol_table);

    build_class_file(class, &mut compilation_context)
}


fn build_class_file(class: &AstClass, mut compilation_context: &mut CompilationContext) -> CompileResult<ClassFile<'static>> {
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


struct ObjectReference {
    // todo: can we use a reference instead?
    class_path: String,
    class_id: u16,
}
