use crate::compiler::context::resolver::{ResolvedEntity, Resolver};
use crate::compiler::context::state_stack::StateStack;
use crate::compiler::data_type::DataType;
use crate::compiler::result::EMPTY_OK;
use crate::compiler::symbol_table::SymbolTable;
use crate::compiler::{CompileError, CompileResult, EmptyCompileResult, ObjectReference};
use crate::java::ClassLoader;
use ristretto_classfile::ConstantPool;
use std::ops::Not;

pub struct CompilationContext {
    resolver: Resolver,
    constant_pool: ConstantPool<'static>,
    class_loader: ClassLoader,
    this_class: Option<ObjectReference>,
    this_method: Option<String>,
    scoped_object: Option<ObjectReference>,
    stack: StateStack,
    symbol_table: SymbolTable,
}

impl CompilationContext {
    pub(in crate::compiler) fn new(constant_pool: ConstantPool<'static>, class_loader: ClassLoader, symbol_table: SymbolTable) -> CompilationContext {
        CompilationContext {
            constant_pool,
            resolver: Resolver {},
            class_loader,
            this_class: None,
            this_method: None,
            scoped_object: None,
            stack: StateStack::new(),
            symbol_table,
        }
    }

    pub(in crate::compiler) fn register_this_class(&mut self, class_path: String, class_id: u16) {
        self.this_class = Some(ObjectReference { class_path, class_id });
    }

    pub(in crate::compiler) fn register_scoped_method(&mut self, method_name: &String) -> EmptyCompileResult {
        if self.symbol_table.contains_method(method_name).not() {
            return Err(CompileError::UnknownMethod {
                class: self.this_class_path(),
                method: method_name.clone(),
            });
        }
        self.this_method = Some(method_name.clone());
        EMPTY_OK
    }

    pub(in crate::compiler) fn clear_scoped_method(&mut self) {
        self.this_method = None;
    }

    pub(in crate::compiler) fn has_scoped_method(&self) -> bool {
        self.this_method.is_some()
    }

    pub(in crate::compiler) fn scoped_method_return_type(&self) -> CompileResult<&DataType> {
        let name = self.this_method.as_ref().ok_or(CompileError::IllegalMethodStack)?;

        Ok(self.symbol_table.method_named(name).return_type())
    }

    pub(in crate::compiler) fn add_class(&mut self, class_name: &str) -> ristretto_classfile::Result<u16> {
        self.constant_pool.add_class(class_name)
    }

    pub(in crate::compiler) fn symbol_table(&self) -> &SymbolTable {
        &self.symbol_table
    }

    pub(in crate::compiler) fn constant_pool(&self) -> &ConstantPool<'static> {
        &self.constant_pool
    }

    pub(in crate::compiler) fn constant_pool_mut(&mut self) -> &mut ConstantPool<'static> {
        &mut self.constant_pool
    }

    pub(in crate::compiler) fn class_loader_mut(&mut self) -> &mut ClassLoader {
        &mut self.class_loader
    }

    pub(in crate::compiler) fn stack(&self) -> &StateStack {
        &self.stack
    }

    pub(in crate::compiler) fn stack_mut(&mut self) -> &mut StateStack {
        &mut self.stack
    }

    pub(in crate::compiler) fn clear_scoped_object(&mut self) {
        self.scoped_object = None;
    }

    pub(in crate::compiler) fn has_scoped_object(&self) -> bool {
        self.scoped_object.is_some()
    }

    pub(in crate::compiler) fn scoped_class_path(&self) -> Option<String> {
        self.scoped_object.as_ref().map(|o| o.class_path.clone())
    }

    pub(in crate::compiler) fn scoped_class_id(&self) -> Option<u16> {
        self.scoped_object.as_ref().map(|o| o.class_id)
    }

    pub(in crate::compiler) fn push_scoped_object(&mut self, class_path: String, class_id: u16) {
        self.scoped_object = Some(ObjectReference { class_path, class_id })
    }

    pub(in crate::compiler) fn this_class_id(&self) -> u16 {
        self.this_class
            .as_ref()
            .map(|o| o.class_id)
            .expect("This class has not been registered yet")
    }

    pub(in crate::compiler) fn this_class_path(&self) -> String {
        self.this_class
            .as_ref()
            .map(|o| o.class_path.clone())
            .expect("This class has not been registered yet")
    }

    pub(in crate::compiler) fn resolve(&mut self, name: &str) -> CompileResult<ResolvedEntity> {
        if let Some(scoped_object) = &self.scoped_object {
            self.resolver
                .resolve_scoped(name, scoped_object.class_id, scoped_object.class_path.as_str(), &mut self.class_loader)
        } else {
            self.resolver.resolve_unscoped(name, &self.stack, &mut self.class_loader)
        }
    }
}
