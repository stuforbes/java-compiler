use std::rc::Rc;
use crate::compiler::{CompileError, CompileResult};
use crate::java::ClassLoader;

pub(super) fn map_data_type(string: &str, is_array: bool, class_loader: &mut ClassLoader) -> CompileResult<DataType> {
    let data_type = map_data_type_inner(string, class_loader)?;
    if is_array {
        Ok(DataType::Array(Rc::new(data_type)))
    } else {
        Ok(data_type)
    }
}

fn map_data_type_inner(string: &str, class_loader: &mut ClassLoader) -> CompileResult<DataType> {
    Ok(match string {
        "boolean" => DataType::BooleanPrimitive,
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

#[derive(Debug, Clone, PartialEq)]
pub enum DataType {
    BooleanPrimitive,
    BytePrimitive,
    CharPrimitive,
    DoublePrimitive,
    FloatPrimitive,
    IntPrimitive,
    LongPrimitive,
    ShortPrimitive,
    Void,
    Object(String),
    Array(Rc<DataType>),
}
impl DataType {
    pub(super) fn print_descriptor(&self, output: &mut String) {
        match self {
            DataType::BooleanPrimitive => output.push('Z'),
            DataType::BytePrimitive => output.push('B'),
            DataType::CharPrimitive => output.push('C'),
            DataType::DoublePrimitive => output.push('D'),
            DataType::FloatPrimitive => output.push('F'),
            DataType::IntPrimitive => output.push('I'),
            DataType::LongPrimitive => output.push('J'),
            DataType::ShortPrimitive => output.push('S'),
            DataType::Void => output.push('V'),
            DataType::Object(path) => {
                output.push('L');
                output.push_str(path.replace('.', "/").as_str());
                output.push(';');
            },
            DataType::Array(delegate) => {
                output.push('[');
                delegate.print_descriptor(output);
            }
        }
    }
}