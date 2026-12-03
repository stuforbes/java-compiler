use java_compiler::test_support::compile_source_and_assert_output_is;

#[cfg(test)]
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
}