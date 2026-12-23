use crate::ast::Statement;
use crate::ast::{AstClass, AstMethod, AstParameter};
use crate::ast::{Expression, SyntaxError};
use crate::build_ast;
use crate::test_support::{ComparisonResult, check_and_report_difference, check_and_report_difference_nested, do_comparison};

use std::fs;

const CLASS_WRAPPER: &str = r"public class Simple {%%}";

pub fn build_class_from_source_file_and_compare(file_path: &str, expected_class: AstClass) {
    let source = fs::read_to_string(file_path)
        .expect(format!("Could not read file: {:}", file_path).as_str());

    let actual_class = build_ast(source.as_str());

    let result = do_comparison(&expected_class, &actual_class.class(), "Class", check_and_report_difference_in_class);

    assert_eq!(ComparisonResult::Match, result, "Not a match: {:}", result)
}

pub fn build_method_only_and_compare(content: &str, expected_method: AstMethod) {
    let source = CLASS_WRAPPER.replace("%%", content);

    let result = build_ast(source.as_str());
    let ast_class = result.class();
    assert_eq!(1, ast_class.methods().len());

    let actual_first_method = &ast_class.methods().first().unwrap();
    let result = do_comparison(&expected_method, actual_first_method, "Method", check_and_report_differences_in_methods);

    assert_eq!(ComparisonResult::Match, result, "Not a match {:}", result);
}

pub fn build_ast_class(content: &str) -> (AstClass<'static>, Vec<SyntaxError>) {
    // Note the leak() function here - we declare a string here that has to outlive
    // this function, as it is used within the AstClass.
    // We wouldn't do this in prod code, but for tests it's ok
    let source: &'static str = CLASS_WRAPPER.replace("%%", content).leak();

    build_ast(source).into_parts()
}

fn check_and_report_difference_in_class(expected_class: &AstClass, actual_class: &AstClass, name: &str, differences: &mut Vec<String>) {
    check_and_report_difference(
        expected_class.name(),
        actual_class.name(),
        format!("{:}.name", name).as_str(),
        differences,
    );
    check_and_report_difference(
        expected_class.is_final(),
        actual_class.is_final(),
        format!("{:}.final", name).as_str(),
        differences,
    );
    check_and_report_difference(
        expected_class.is_static(),
        actual_class.is_static(),
        format!("{:}.static", name).as_str(),
        differences,
    );
    check_and_report_difference(
        expected_class.scope(),
        actual_class.scope(),
        format!("{:}.scope", name).as_str(),
        differences,
    );
    check_and_report_difference_nested(
        expected_class.methods(),
        actual_class.methods(),
        format!("{:}.method", name).as_str(),
        differences,
        check_and_report_differences_in_methods,
    );
}

fn check_and_report_differences_in_methods(expected_method: &AstMethod, actual_method: &AstMethod, name: &str, differences: &mut Vec<String>) {
    check_and_report_difference(
        expected_method.name(),
        actual_method.name(),
        format!("{:}.name", name).as_str(),
        differences,
    );
    check_and_report_difference(
        expected_method.is_static(),
        actual_method.is_static(),
        format!("{:}.static", name).as_str(),
        differences,
    );
    check_and_report_difference(
        expected_method.is_final(),
        actual_method.is_final(),
        format!("{:}.final", name).as_str(),
        differences,
    );
    check_and_report_difference(
        expected_method.return_type(),
        actual_method.return_type(),
        format!("{:}.return_type", name).as_str(),
        differences,
    );
    check_and_report_difference_nested(
        expected_method.parameters(),
        actual_method.parameters(),
        format!("{:}.parameters", name).as_str(),
        differences,
        check_and_report_differences_in_parameters,
    );
    check_and_report_difference_nested(
        expected_method.statements(),
        actual_method.statements(),
        format!("{:}.statements", name).as_str(),
        differences,
        |expected_statement, actual_statement, name, differences| {
            check_and_report_differences_in_statements(expected_statement, actual_statement, name, differences)
        },
    );
}

fn check_and_report_differences_in_parameters(
    expected_parameter: &AstParameter,
    actual_parameter: &AstParameter,
    name: &str,
    differences: &mut Vec<String>,
) {
    check_and_report_difference(
        expected_parameter.param_name(),
        actual_parameter.param_name(),
        format!("{:}.param_name", name).as_str(),
        differences,
    );
    check_and_report_difference(
        expected_parameter.param_type(),
        actual_parameter.param_type(),
        format!("{:}.param_type", name).as_str(),
        differences,
    );
}

#[allow(unreachable_patterns)]
fn check_and_report_differences_in_statements(
    expected_statement: &Statement,
    actual_statement: &Statement,
    name: &str,
    differences: &mut Vec<String>,
) {
    match (expected_statement, actual_statement) {
        (
            Statement::Expression {
                expression: expected_expression,
            },
            Statement::Expression {
                expression: actual_expression,
            },
        ) => check_and_report_differences_in_expressions(
            expected_expression,
            actual_expression,
            format!("{:}.expression", name).as_str(),
            differences,
        ),
        (
            Statement::VariableAssignment {
                name: expected_name,
                var_type: expected_var_type,
                is_final: expected_is_final,
                is_array: expected_is_array,
                value: expected_value,
            },
            Statement::VariableAssignment {
                name: actual_name,
                var_type: actual_var_type,
                is_final: actual_is_final,
                is_array: actual_is_array,
                value: actual_value,
            },
        ) => {
            check_and_report_difference(expected_name, actual_name, format!("{:}.name", name).as_str(), differences);
            check_and_report_difference(expected_var_type, actual_var_type, format!("{:}.var_type", name).as_str(), differences);
            check_and_report_difference(expected_is_final, actual_is_final, format!("{:}.is_final", name).as_str(), differences);
            check_and_report_difference(expected_is_array, actual_is_array, format!("{:}.is_array", name).as_str(), differences);
            check_and_report_differences_in_expressions(expected_value, actual_value, format!("{:}.value", name).as_str(), differences);
        }
        (expected, actual) => differences.push(format!("{:} is different. Expected {:?} but was {:?}", name, expected, actual).to_string()),
    }
}

fn check_and_report_differences_in_expressions(
    expected_expression: &Expression,
    actual_expression: &Expression,
    name: &str,
    differences: &mut Vec<String>,
) {
    match (expected_expression, actual_expression) {
        (
            Expression::Call {
                method_name: expected_method_name,
                arguments: expected_arguments,
            },
            Expression::Call {
                method_name: actual_method_name,
                arguments: actual_arguments,
            },
        ) => {
            check_and_report_difference(
                &expected_method_name,
                &actual_method_name,
                format!("{:}.method_name", name).as_str(),
                differences,
            );
            check_and_report_difference_nested(
                &expected_arguments,
                &actual_arguments,
                format!("{:}.arguments", name).as_str(),
                differences,
                |expected_argument, actual_argument, name, differences| {
                    check_and_report_differences_in_expressions(expected_argument, actual_argument, name, differences)
                },
            );
        }
        (
            Expression::ArrayInitialisation {
                array_type: expected_array_type,
                parameters: expected_parameters,
            },
            Expression::ArrayInitialisation {
                array_type: actual_array_type,
                parameters: actual_parameters,
            },
        ) => {
            check_and_report_difference(
                expected_array_type,
                actual_array_type,
                format!("{:}.array_type", name).as_str(),
                differences,
            );
            check_and_report_difference_nested(
                expected_parameters,
                actual_parameters,
                format!("{:}.parameters", name).as_str(),
                differences,
                check_and_report_differences_in_expressions,
            );
        }
        (Expression::StringLiteral { value: expected_value }, Expression::StringLiteral { value: actual_value }) => {
            check_and_report_difference(expected_value, actual_value, format!("{:}.value", name).as_str(), differences);
        }
        (
            Expression::Variable {
                name: expected_name,
                type_def: expected_type_def,
            },
            Expression::Variable {
                name: actual_name,
                type_def: actual_type_def,
            },
        ) => {
            check_and_report_difference(expected_name, actual_name, format!("{:}.name", name).as_str(), differences);
            check_and_report_difference(expected_type_def, actual_type_def, format!("{:}.type_def", name).as_str(), differences);
        }
        (Expression::IntegerLiteral { value: expected_value }, Expression::IntegerLiteral { value: actual_value }) => {
            check_and_report_difference(expected_value, actual_value, format!("{:}.value", name).as_str(), differences);
        }
        (Expression::BooleanLiteral { value: expected_value }, Expression::BooleanLiteral { value: actual_value }) => {
            check_and_report_difference(expected_value, actual_value, format!("{:}.value", name).as_str(), differences);
        }
        (
            Expression::ChildIdentifier {
                parent: expected_parent,
                name: expected_name,
            },
            Expression::ChildIdentifier {
                parent: actual_parent,
                name: actual_name,
            },
        ) => {
            check_and_report_differences_in_expressions(expected_parent, actual_parent, format!("{:}.parent", name).as_str(), differences);
            check_and_report_difference(expected_name, actual_name, format!("{:}.name", name).as_str(), differences);
        }
        (
            Expression::Assignment {
                name: expected_name,
                type_def: expected_type_def,
                value: expected_value,
            },
            Expression::Assignment {
                name: actual_name,
                type_def: actual_type_def,
                value: actual_value,
            },
        ) => {
            check_and_report_difference(expected_name, actual_name, format!("{:}.name", name).as_str(), differences);
            check_and_report_difference(expected_type_def, actual_type_def, format!("{:}.type_def", name).as_str(), differences);
            check_and_report_differences_in_expressions(expected_value, actual_value, format!("{:}.value", name).as_str(), differences);
        }
        (
            Expression::ObjectExpression {
                parent: expected_parent,
                child: expected_child,
            },
            Expression::ObjectExpression {
                parent: actual_parent,
                child: actual_child,
            },
        ) => {
            check_and_report_differences_in_expressions(expected_parent, actual_parent, format!("{:}.parent", name).as_str(), differences);
            check_and_report_differences_in_expressions(expected_child, actual_child, format!("{:}.child", name).as_str(), differences);
        }
        (Expression::StaticIdentifier { name: expected_name }, Expression::StaticIdentifier { name: actual_name }) => {
            check_and_report_difference(expected_name, actual_name, format!("{:}.name", name).as_str(), differences);
        }
        (unknown_expected, unknown_actual) => differences.push(
            format!(
                "Unsure how to compare {:}. Expected {:?} but was {:?}",
                name, unknown_expected, unknown_actual
            )
            .to_string(),
        ),
    }
}
