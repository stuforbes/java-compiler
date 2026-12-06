
#[derive(Eq, PartialEq, Ord, PartialOrd, Hash, Debug, Copy, Clone)]
pub enum ClassState {
    Initial,
    ClassScope,
    ClassDefinition,
    ClassName,
    ClassBody,

    MethodQualifier,
    MethodStatic,
    MethodReturn,
    MethodReturnArrayIndicatorStart,
    MethodReturnArrayIndicatorEnd,
    MethodName,
    MethodParameters,
    MethodParameterType,
    MethodParameterArrayIndicatorStart,
    MethodParameterArrayIndicatorEnd,
    MethodParameterName,
    MethodParametersEnd,
    MethodBody,

    ClassEnd,
    Eof,
}