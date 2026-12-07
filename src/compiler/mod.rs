mod compilation_context;
mod resolved_class;
mod resolver;
mod result;
mod state_stack;
mod symbol_table;
mod class_builder;

use crate::ast::AstClass;
use crate::compiler::class_builder::build_class_file;
use crate::compiler::compilation_context::CompilationContext;
pub use crate::compiler::result::{CompileError, CompileResult, EmptyCompileResult, wrap};
use crate::compiler::symbol_table::build_symbol_table_for_class;
use crate::java::new_class_loader;
use ristretto_classfile::{ClassFile, ConstantPool};

pub(super) fn compile(class: &AstClass) -> CompileResult<ClassFile<'static>> {
    let constant_pool = ConstantPool::default();
    let mut class_loader = new_class_loader();
    let symbol_table = build_symbol_table_for_class(class, &mut class_loader);
    let mut compilation_context = CompilationContext::new(constant_pool, class_loader, symbol_table);

    build_class_file(class, &mut compilation_context)
}


struct ObjectReference {
    // todo: can we use a reference instead?
    class_path: String,
    class_id: u16,
}
