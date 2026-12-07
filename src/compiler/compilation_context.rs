use ristretto_classfile::ConstantPool;
use crate::compiler::{CompileResult, ObjectReference};
use crate::compiler::resolver::{ResolvedEntity, Resolver};
use crate::compiler::state_stack::StateStack;
use crate::compiler::symbol_table::{DataType, SymbolTable};
use crate::java::ClassLoader;

pub(super) struct CompilationContext {
    resolver: Resolver,
    constant_pool: ConstantPool<'static>,
    class_loader: ClassLoader,
    this_class: Option<ObjectReference>,
    scoped_object: Option<ObjectReference>,
    stack: StateStack,
    symbol_table: SymbolTable
}

impl CompilationContext {
    pub(super) fn new(constant_pool: ConstantPool<'static>, class_loader: ClassLoader, symbol_table: SymbolTable) -> CompilationContext {
        CompilationContext {
            constant_pool,
            resolver: Resolver {},
            class_loader,
            this_class: None,
            scoped_object: None,
            stack: StateStack::new(),
            symbol_table,
        }
    }

    pub(super) fn register_this_class(&mut self, class_path: String, class_id: u16) {
        self.this_class = Some(ObjectReference { class_path, class_id });
    }

    pub(super) fn register_method(&mut self, method_name: String, return_data_type: DataType, parameters: Vec<DataType>) {
        self.symbol_table.register_method(
            method_name,
            return_data_type,
            parameters,
        )
    }

    pub(super) fn add_class(&mut self, class_name: &str) -> ristretto_classfile::Result<u16> {
        self.constant_pool.add_class(class_name)
    }
    
    pub(super) fn symbol_table(&self) -> &SymbolTable {
        &self.symbol_table
    }

    pub(super) fn constant_pool(&self) -> &ConstantPool<'static> {
        &self.constant_pool
    }

    pub(super) fn constant_pool_mut(&mut self) -> &mut ConstantPool<'static> {
        &mut self.constant_pool
    }

    pub(super) fn class_loader_mut(&mut self) -> &mut ClassLoader {
        &mut self.class_loader
    }

    pub(super) fn stack_mut(&mut self) -> &mut StateStack {
        &mut self.stack
    }

    pub(super) fn clear_scoped_object(&mut self) {
        self.scoped_object = None;
    }

    pub(super) fn has_scoped_object(&self) -> bool {
        self.scoped_object.is_some()
    }

    pub(super) fn scoped_class_path(&self) -> Option<String> {
        self.scoped_object
            .as_ref()
            .map(|o| o.class_path.clone())
    }

    pub(super) fn scoped_class_id(&self) -> Option<u16> {
        self.scoped_object
            .as_ref()
            .map(|o| o.class_id)
    }

    pub(super) fn push_scoped_object(&mut self, class_path: String, class_id: u16) {
        self.scoped_object = Some(ObjectReference{ class_path, class_id })
    }

    pub(super) fn this_class_id(&self) -> u16 {
        self.this_class
            .as_ref()
            .map(|o| o.class_id)
            .expect("This class has not been registered yet")
    }

    pub(super) fn this_class_path(&self) -> String {
        self.this_class
            .as_ref()
            .map(|o| o.class_path.clone())
            .expect("This class has not been registered yet")
    }

    pub(super) fn resolve(&mut self, name: &str) -> CompileResult<ResolvedEntity> {
        if let Some(scoped_object) = &self.scoped_object {
            self.resolver.resolve_scoped(name, scoped_object.class_id, scoped_object.class_path.as_str(), &mut self.class_loader)
        } else {
            self.resolver.resolve_unscoped(name, &self.stack, &mut self.class_loader)
        }
    }
}
