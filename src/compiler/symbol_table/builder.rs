use std::rc::Rc;
use crate::ast::{AstClass, AstParameter};
use crate::compiler::result::{CompileError, CompileResult};
use crate::compiler::symbol_table::{DataType, SymbolTable};
use crate::java::ClassLoader;

pub(crate) fn build_symbol_table_for_class(class: &AstClass, class_loader: &mut ClassLoader) -> CompileResult<SymbolTable> {
    let mut symbol_table = SymbolTable::new();
    
    for method in class.methods() {
        let return_type = map_data_type(method.return_type(), method.return_type_is_array(), class_loader)?;
        let parameters = map_parameters(method.parameters(), class_loader)?;
        symbol_table.register_method(method.name().to_string(), return_type, parameters);
    }
    
    Ok(symbol_table)
}

fn map_parameters(parameters: &Vec<AstParameter>, class_loader: &mut ClassLoader) -> CompileResult<Vec<DataType>> {
    parameters
        .iter()
        .map(|p| map_data_type(p.param_type(), p.is_array(), class_loader))
        .collect()
}

fn map_data_type(string: &str, is_array: bool, class_loader: &mut ClassLoader) -> CompileResult<DataType> {
    let data_type = map_data_type_inner(string, class_loader)?;
    if is_array {
        Ok(DataType::Array(Rc::new(data_type)))
    } else {
        Ok(data_type)
    }
}

fn map_data_type_inner(string: &str, class_loader: &mut ClassLoader) -> CompileResult<DataType> {
    Ok(match string {
        "bool" => DataType::BooleanPrimitive,
        "byte" => DataType::BytePrimitive,
        "char" => DataType::CharPrimitive,
        "double" => DataType::DoublePrimitive,
        "float" => DataType::FloatPrimitive,
        "int" => DataType::IntPrimitive,
        "long" => DataType::LongPrimitive,
        "short" => DataType::ShortPrimitive,
        "void" => DataType::Void,
        _ => class_loader
            .load(string)
            .map(|class| DataType::Object(class.path().to_string()))
            .ok_or_else(|| CompileError::UnknownClass(string.to_string()))?,
    })
}
