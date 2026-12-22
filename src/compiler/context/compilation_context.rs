use crate::compiler::context::resolver::{ResolvedEntity, Resolver};
use crate::compiler::context::state_stack::StateStack;
use crate::compiler::data_type::DataType;
use crate::compiler::result::EMPTY_OK;
use crate::compiler::symbol_table::SymbolTable;
use crate::compiler::{CompileError, CompileResult, EmptyCompileResult, ObjectReference};
use crate::java::ClassLoader;
use ristretto_classfile::ConstantPool;

pub struct CompilationContext {
    resolver: Resolver,
    constant_pool: ConstantPool<'static>,
    class_loader: ClassLoader,
    current_class: Option<ObjectReference>,
    current_method: Option<MethodState>,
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
            current_class: None,
            current_method: None,
            scoped_object: None,
            stack: StateStack::new(),
            symbol_table,
        }
    }

    pub(in crate::compiler) fn register_current_class(&mut self, class_path: String, class_id: u16) {
        self.current_class = Some(ObjectReference { class_path, class_id });
    }

    pub(in crate::compiler) fn register_current_method(&mut self, method_name: &String, is_static: bool) -> EmptyCompileResult {
        if !self.symbol_table.contains_method(method_name) {
            return Err(CompileError::UnknownMethod {
                class: self.current_class_path(),
                method: method_name.clone(),
            });
        }
        self.current_method = Some(MethodState {
            name: method_name.clone(),
            is_static,
            has_returned: false,
        });
        EMPTY_OK
    }

    pub(in crate::compiler) fn clear_current_method(&mut self) {
        self.current_method = None;
    }

    pub(in crate::compiler) fn current_method_name(&self) -> CompileResult<&String> {
        let state = self.current_method.as_ref().ok_or(CompileError::NoEnclosingMethod)?;

        Ok(&state.name)
    }

    pub(in crate::compiler) fn current_method_return_type(&self) -> CompileResult<&DataType> {
        let state = self.current_method.as_ref().ok_or(CompileError::NoEnclosingMethod)?;

        Ok(self.symbol_table.method_named(&state.name).return_type())
    }

    pub(in crate::compiler) fn current_method_has_returned(&self) -> CompileResult<bool> {
        let state = self.current_method.as_ref().ok_or(CompileError::NoEnclosingMethod)?;

        Ok(state.has_returned)
    }

    pub(in crate::compiler) fn current_method_is_static(&self) -> CompileResult<bool> {
        let state = self.current_method.as_ref().ok_or(CompileError::NoEnclosingMethod)?;

        Ok(state.is_static)
    }

    pub(in crate::compiler) fn mark_current_method_as_having_returned(&mut self) -> EmptyCompileResult {
        let state = self.current_method.as_mut().ok_or(CompileError::NoEnclosingMethod)?;

        state.has_returned = true;
        EMPTY_OK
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

    pub(in crate::compiler) fn current_class_id(&self) -> u16 {
        self.current_class
            .as_ref()
            .map(|o| o.class_id)
            .expect("This class has not been registered yet")
    }

    pub(in crate::compiler) fn current_class_path(&self) -> String {
        self.current_class
            .as_ref()
            .map(|o| o.class_path.clone())
            .expect("This class has not been registered yet")
    }

    pub(in crate::compiler) fn resolve(&mut self, name: &str) -> CompileResult<ResolvedEntity> {
        if let Some(current_object) = &self.scoped_object {
            self.resolver
                .resolve_scoped(name, current_object.class_id, current_object.class_path.as_str(), &mut self.class_loader)
        } else {
            self.resolver.resolve_unscoped(name, &self.stack, &mut self.class_loader)
        }
    }
}

struct MethodState {
    name: String,
    has_returned: bool,
    is_static: bool,
}
