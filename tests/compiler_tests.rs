use java_compiler::compiler::CompileError;
use java_compiler::test_support::{compile_source_and_assert_output_is, compile_source_expecting_error};

#[allow(dead_code)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::sync::Once;

    static INIT: Once = Once::new();

    fn init_logger() {
        INIT.call_once(|| {
            env_logger::builder()
                .format(|buf, record| {
                    writeln!(buf,
                             "{}",
                             record.args()
                    )
                })
                .is_test(true)
                .init();
        });
    }
    #[test]
    fn should_compile_simple_hello_world() {
        compile_source_and_assert_output_is("samples/Simple.java", "Simple", "Hello World");
    }

    #[test]
    fn should_compile_string_variable_assignment() {
        compile_source_and_assert_output_is("samples/StringVariableAssignment.java", "StringVariableAssignment", "a string variable");
    }

    #[test]
    fn should_compile_local_method_invocation_returning_a_string() {
        compile_source_and_assert_output_is("samples/MethodInvocationReturningString.java", "MethodInvocationReturningString", "a string returned from a method");
    }

    #[test]
    fn should_compile_local_method_invocation_returning_a_string_array() {
        // init_logger();
        compile_source_and_assert_output_is("samples/MethodInvocationReturningStringArray.java", "MethodInvocationReturningStringArray", "a string array returned from a method");
    }

    #[test]
    fn should_compile_local_method_invocation_with_an_object_parameter() {
        compile_source_and_assert_output_is("samples/MethodInvocationWithObjectParameter.java", "MethodInvocationWithObjectParameter", "a method with an object parameter");
    }

    #[test]
    fn should_fail_to_compile_method_with_unknown_parameter_type() {
        compile_source_expecting_error("samples/UnknownParameterType.java", CompileError::UnknownClass("NoSuchType".to_string()));
    }

    #[test]
    fn should_compile_variable_reassignment() {
        compile_source_and_assert_output_is("samples/VariableReassignment.java", "VariableReassignment", "second value");
    }

    #[test]
    fn should_fail_to_compile_variable_redeclared_in_same_scope() {
        compile_source_expecting_error("samples/VariableRedeclaration.java", CompileError::VariableAlreadyDefined("message".to_string()));
    }

    #[test]
    fn should_fail_to_compile_assignment_to_undeclared_variable() {
        compile_source_expecting_error("samples/AssignmentToUndeclaredVariable.java", CompileError::UnknownVariable("message".to_string()));
    }

    #[test]
    fn should_fail_to_compile_reassignment_of_final_variable() {
        compile_source_expecting_error("samples/FinalVariableReassignment.java", CompileError::AssignmentToFinalVariable("message".to_string()));
    }

    #[test]
    fn should_compile_method_with_boolean_parameter() {
        compile_source_and_assert_output_is("samples/BooleanParameter.java", "BooleanParameter", "a method with a boolean parameter");
    }

    #[test]
    #[ignore = "locals are always stored and loaded with Astore/Aload, so the JVM rejects ints with a VerifyError"]
    fn should_compile_int_variable() {
        compile_source_and_assert_output_is("samples/IntVariable.java", "IntVariable", "an int variable");
    }

    #[test]
    #[ignore = "locals are always stored and loaded with Astore/Aload, so the JVM rejects primitives with a VerifyError"]
    fn should_compile_primitive_parameters_copied_to_locals() {
        // aMethod is never called, but the JVM verifies every method when the class loads.
        // Covers Iload/Istore (byte, char, short, int), Lload/Lstore, Fload/Fstore and Dload/Dstore,
        // with long and double taking two slots each.
        compile_source_and_assert_output_is("samples/PrimitiveParameterCopies.java", "PrimitiveParameterCopies", "primitive parameters copied to locals");
    }

    #[test]
    #[ignore = "array local declarations panic in the parser, and the compiler records them with is_array = false"]
    fn should_compile_int_array_variable() {
        // An int[] must be stored with Astore. If is_array is dropped, it is recorded as an int,
        // which breaks once stores are chosen by type (Istore). Avoids reading an element, as
        // array access always uses Aaload today.
        compile_source_and_assert_output_is("samples/IntArrayVariable.java", "IntArrayVariable", "an int array variable");
    }
}
