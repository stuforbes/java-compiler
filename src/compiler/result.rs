use crate::ast::SyntaxError;
use crate::compiler::DataType;

pub type CompileResult<T> = Result<T, CompileError>;
pub type EmptyCompileResult = CompileResult<()>;

pub const EMPTY_OK: EmptyCompileResult = Ok(());

#[derive(Debug, PartialEq)]
pub enum CompileError {
    SyntaxErrors(Vec<SyntaxError>),
    Ristretto(ristretto_classfile::Error),
    FileSystem(String),
    UnknownClass(String),
    UnknownMethod { class: String, method: String },
    UnknownField { class: String, field: String },
    ResolutionFailure,
    VariableAlreadyDefined(String),
    UnknownVariable(String),
    AssignmentToFinalVariable(String),
    VoidAssignment,
    NonStaticMethodFromStaticContext(String),
    NoEnclosingMethod,
    UnexpectedReturnValue { method_name: String, return_type: DataType },
    MissingReturnValue(String),
    UnreachableStatement(String),
}

pub fn wrap<T>(result: ristretto_classfile::Result<T>) -> CompileResult<T> {
    result.map_err(|e| CompileError::Ristretto(e))
}
