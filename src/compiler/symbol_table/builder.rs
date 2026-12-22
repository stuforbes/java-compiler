use crate::ast::{AstClass, AstParameter};
use crate::compiler::data_type::map_data_type;
use crate::compiler::result::CompileResult;
use crate::compiler::symbol_table::{DataType, SymbolTable};
use crate::java::ClassLoader;

pub(crate) fn build_symbol_table_for_class(class: &AstClass, class_loader: &mut ClassLoader) -> CompileResult<SymbolTable> {
    let mut symbol_table = SymbolTable::new();

    for method in class.methods() {
        let return_type = map_data_type(method.return_type(), method.return_type_is_array(), class_loader)?;
        let parameters = map_parameters(method.parameters(), class_loader)?;
        symbol_table.register_method(method.name().to_string(), method.is_static(), return_type, parameters);
    }

    Ok(symbol_table)
}

fn map_parameters(parameters: &Vec<AstParameter>, class_loader: &mut ClassLoader) -> CompileResult<Vec<DataType>> {
    parameters
        .iter()
        .map(|p| map_data_type(p.param_type(), p.is_array(), class_loader))
        .collect()
}
