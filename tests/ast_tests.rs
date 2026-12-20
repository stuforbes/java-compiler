use java_compiler::ast::Expression;
use java_compiler::ast::Statement;
use java_compiler::ast::{AstClass, AstMethod, AstParameter, AstScope};
use java_compiler::test_support::{build_ast_class, build_class_from_source_file_and_compare, build_method_only_and_compare};

#[test]
fn should_build_simple_ast() {
    build_class_from_source_file_and_compare(
        "samples/Simple.java",
        AstClass::new(
            "Simple",
            AstScope::Public,
            false,
            false,
            vec![AstMethod::new(
                "main",
                AstScope::Public,
                false,
                true,
                "void",
                false,
                vec![AstParameter::new("args", "String", false)],
                vec![Statement::new_expression_statement(Expression::new_object_expression(
                    Expression::new_static_identifier("System"),
                    Expression::new_object_expression(
                        Expression::new_static_identifier("out"),
                        Expression::new_call("println", vec![Expression::new_string_literal("Hello World")]),
                    ),
                ))],
            )],
        ),
    );
}

#[test]
fn should_build_method_with_string_variable_assignment() {
    build_method_only_and_compare(
        r#"
        public static void main(String[] args) {
            String message = "hello";
            System.out.println(message);
        }
        "#,
        AstMethod::new(
            "main",
            AstScope::Public,
            false,
            true,
            "void",
            false,
            vec![AstParameter::new("args", "String", false)],
            vec![
                Statement::new_var_assignment("message", Some("String"), false, false, Expression::new_string_literal("hello")),
                Statement::new_expression_statement(Expression::new_object_expression(
                    Expression::new_static_identifier("System"),
                    Expression::new_object_expression(
                        Expression::new_static_identifier("out"),
                        Expression::new_call("println", vec![Expression::new_static_identifier("message")]),
                    ),
                )),
            ],
        ),
    );
}

#[test]
fn syntax_error_in_method_body_should_not_consume_closing_brace() {
    let source = r#"
        public static void first() {
            foo bar baz;
        }

        public static void second() {
        }
    "#;

    let (class, syntax_errors) = build_ast_class(source);

    let method_names: Vec<&str> = class.methods().iter().map(|m| m.name()).collect();
    assert_eq!(vec!["first", "second"], method_names);

    assert_eq!(1, syntax_errors.len());
    assert_eq!(3, syntax_errors[0].line());
    assert_eq!("Unexpected token", syntax_errors[0].message());
}

#[test]
fn can_map_boolean_assignment() {
    let source = r#"
        public static void method() {
            boolean value = true;
        }
    "#;

    build_method_only_and_compare(
        source,
        AstMethod::new(
            "method",
            AstScope::Public,
            false,
            true,
            "void",
            false,
            vec![],
            vec![Statement::new_var_assignment(
                "value",
                Some("boolean"),
                false,
                false,
                Expression::new_boolean_literal(true),
            )],
        ),
    )
}

#[test]
fn should_build_final_variable_declaration() {
    build_method_only_and_compare(
        r#"
        public static void main(String[] args) {
            final String message = "hello";
        }
        "#,
        AstMethod::new(
            "main",
            AstScope::Public,
            false,
            true,
            "void",
            false,
            vec![AstParameter::new("args", "String", false)],
            vec![Statement::new_var_assignment(
                "message",
                Some("String"),
                true,
                false,
                Expression::new_string_literal("hello"),
            )],
        ),
    );
}

#[test]
fn should_build_array_variable_declaration() {
    build_method_only_and_compare(
        r#"
        public static void main(String[] args) {
            String[] message = new String[]{"hello", "world"};
        }
        "#,
        AstMethod::new(
            "main",
            AstScope::Public,
            false,
            true,
            "void",
            false,
            vec![AstParameter::new("args", "String", false)],
            vec![Statement::new_var_assignment(
                "message",
                Some("String"),
                false,
                true,
                Expression::new_array_initialisation(
                    "String",
                    vec![Expression::new_string_literal("hello"), Expression::new_string_literal("world")],
                ),
            )],
        ),
    );
}

#[test]
fn should_build_array_variable_declaration_with_array_indicator_after_variable_name() {
    build_method_only_and_compare(
        r#"
        public static void main(String[] args) {
            String message[] = new String[]{"hello", "world"};
        }
        "#,
        AstMethod::new(
            "main",
            AstScope::Public,
            false,
            true,
            "void",
            false,
            vec![AstParameter::new("args", "String", false)],
            vec![Statement::new_var_assignment(
                "message",
                Some("String"),
                false,
                true,
                Expression::new_array_initialisation(
                    "String",
                    vec![Expression::new_string_literal("hello"), Expression::new_string_literal("world")],
                ),
            )],
        ),
    );
}


#[test]
#[ignore = "array initialisation in this form is not implemented yet"]
fn should_build_array_variable_declaration_with_compact_array_initialisation() {
    build_method_only_and_compare(
        r#"
        public static void main(String[] args) {
            String[] message = {"hello", "world"};
        }
        "#,
        AstMethod::new(
            "main",
            AstScope::Public,
            false,
            true,
            "void",
            false,
            vec![AstParameter::new("args", "String", false)],
            vec![Statement::new_var_assignment(
                "message",
                Some("String"),
                false,
                true,
                Expression::new_array_initialisation(
                    "String",
                    vec![Expression::new_string_literal("hello"), Expression::new_string_literal("world")],
                ),
            )],
        ),
    );
}

#[test]
fn should_raise_syntax_error_if_final_variable_declared_without_type() {
    let source = r#"
        public static void first() {
            final message = "a message";
        }
    "#;
    let (_, syntax_errors) = build_ast_class(source);

    assert_eq!(1, syntax_errors.len());
    assert_eq!(3, syntax_errors[0].line());
    assert_eq!("Unexpected token", syntax_errors[0].message());
    assert_eq!("final", syntax_errors[0].token());
}
