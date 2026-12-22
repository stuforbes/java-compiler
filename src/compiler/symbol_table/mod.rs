mod builder;

use std::collections::HashMap;

pub(super) use builder::build_symbol_table_for_class;
use crate::compiler::data_type::DataType;

#[allow(dead_code)]
pub struct SymbolTable {
    fields: HashMap<String, FieldSymbol>,
    // TODO: This is not right - it doesn't handle method overloading
    methods: HashMap<String, MethodSymbol>,
}

#[allow(dead_code)]
impl SymbolTable {
    pub fn new() -> Self {
        Self {
            fields: HashMap::new(),
            methods: HashMap::new(),
        }
    }

    pub fn contains_field(&self, name: &String) -> bool {
        self.fields.contains_key(name)
    }

    pub fn register_field(&mut self, name: String, data_type: DataType) {
        if self.contains_field(&name) {
            panic!("Field {} already exists", name)
        }

        self.fields.insert(name, FieldSymbol { field_type: data_type });
    }

    pub fn contains_method(&self, name: &String) -> bool {
        self.methods.contains_key(name)
    }

    pub fn method_named(&self, name: &String) -> &MethodSymbol {
        self.methods.get(name)
            .expect(format!("Could not find method {}", name).as_str())
    }

    pub fn register_method(&mut self, name: String, is_static: bool, return_type: DataType, parameters: Vec<DataType>) {
        if self.contains_method(&name) {
            panic!("Method {} already exists", name)
        }

        self.methods.insert(name, MethodSymbol { is_static, return_type, parameters });
    }
}

#[allow(dead_code)]
pub struct FieldSymbol {
    field_type: DataType,
}

pub struct MethodSymbol {
    is_static: bool,
    return_type: DataType,
    parameters: Vec<DataType>,
}
impl MethodSymbol {
    pub fn descriptor(&self) -> String {
        let mut descriptor = String::new();
        descriptor.push('(');
        for parameter in &self.parameters {
            parameter.print_descriptor(&mut descriptor);
        }
        descriptor.push(')');
        self.return_type.print_descriptor(&mut descriptor);
        descriptor
    }
    
    pub(super) fn is_static(&self) -> bool {
        self.is_static
    }

    pub(super) fn return_type(&self) -> &DataType {
        &self.return_type
    }
}

