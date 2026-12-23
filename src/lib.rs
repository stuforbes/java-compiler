pub mod ast;
pub mod compiler;
pub mod java;
pub mod test_support;
pub mod tools;

use crate::ast::{AstClass, build_ast};
use crate::compiler::{CompileError, EmptyCompileResult};
use ristretto_classfile::ClassFile;
use std::fs;

pub fn compile(source_file_path: &str) -> EmptyCompileResult {
    let source = fs::read_to_string(source_file_path)
        .map_err(|e| CompileError::FileSystem(e.to_string()))?;

    let ast_result = build_ast(source.as_str());

    if ast_result.has_errors() {
        Err(CompileError::SyntaxErrors(ast_result.syntax_errors()))
    } else {
        compile_class(ast_result.class())
    }
}

fn compile_class(ast_class: AstClass) -> EmptyCompileResult {
    let name = ast_class.name();

    compiler::compile(&ast_class).and_then(|cf| write(name, cf))
}

fn write(file_name: &str, class_file: ClassFile) -> EmptyCompileResult {
    let mut buffer = Vec::new();
    class_file.to_bytes(&mut buffer)?;

    fs::write("{name}.class".replace("{name}", file_name), buffer).map_err(|e| CompileError::FileSystem(e.to_string()))
}
