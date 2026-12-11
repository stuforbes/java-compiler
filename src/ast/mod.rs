use std::ops::Not;
use crate::ast::class_state::ClassState;
use crate::ast::parser::AstParser;
use crate::ast::statement::AstStatementBuilder;
use crate::ast::syntax_errors::SyntaxErrors;
use model::class_builder::{Build, ClassBuilder};

mod class_state;
mod expression;
mod statement;
mod parser;
mod syntax_errors;
mod log;
mod model;
mod scanner;

pub use expression::Expression;
pub use model::class::{AstClass, AstMethod, AstParameter, AstScope};
pub use statement::Statement;
pub(super) use syntax_errors::SyntaxError;

use crate::ast::scanner::{Token, TokenType};

pub(crate) struct AstResult<'a> {
    class: AstClass<'a>,
    syntax_errors: Vec<SyntaxError>,
}

impl <'a> AstResult<'a> {
    pub(super) fn class(self) -> AstClass<'a> {
        self.class
    }
    
    pub(super) fn has_errors(&self) -> bool {
        self.syntax_errors.is_empty().not()
    }
    
    pub(super) fn syntax_errors(self) -> Vec<SyntaxError> {
        self.syntax_errors
    }

    pub(super) fn into_parts(self) -> (AstClass<'a>, Vec<SyntaxError>) {
        (self.class, self.syntax_errors)
    }
}

#[allow(clippy::needless_lifetimes)]
pub(super) fn build_ast<'a>(source: &'a str) -> AstResult<'a> {
    let tokens = scanner::scan(source);
    to_ast(tokens)
}


fn to_ast<'a>(tokens: Vec<Token<'a>>) -> AstResult<'a> {
    let mut parser = AstParser::for_tokens(tokens);
    let syntax_errors = SyntaxErrors::new();
    let mut class_state_machine = class_state::load_state_machine();
    let mut class_builder = ClassBuilder::new();

    while parser.has_more_tokens() {
        let token = parser.next_token();
        if let Some(state) = class_state_machine.on_token(token.token_type()) {
            match state {
                ClassState::Initial => {
                    // No op
                }
                ClassState::ClassScope => class_builder.with_scope(scope_for(token.token_type())),
                ClassState::ClassDefinition => {
                    // TODO: Figure out how to put class builder creation here
                }
                ClassState::ClassName => class_builder.named(token.lexeme()),
                ClassState::ClassBody => {
                    // No op
                }
                ClassState::MethodQualifier => {
                    class_builder.with_new_method();
                    class_builder
                        .latest_method()
                        .with_scope(scope_for(token.token_type()));
                }
                ClassState::MethodStatic => class_builder.latest_method().as_static(),
                ClassState::MethodReturn => {
                    let method = class_builder.latest_method();
                    method.with_return_type(token.lexeme())
                }
                ClassState::MethodReturnArrayIndicatorStart => {
                    // No op
                }
                ClassState::MethodReturnArrayIndicatorEnd => {
                    let method = class_builder.latest_method();
                    method.return_type_is_array(true);
                }
                ClassState::MethodName => {
                    let method = class_builder.latest_method();
                    method.with_name(token.lexeme())
                }
                ClassState::MethodParameters => {
                    // No op
                }
                ClassState::MethodParameterType => {
                    let method = class_builder.latest_method();
                    method.with_new_parameter();
                    method.latest_parameter().with_type(token.lexeme())
                }
                ClassState::MethodParameterArrayIndicatorStart => {
                    // No op
                }
                ClassState::MethodParameterArrayIndicatorEnd => {
                    let method = class_builder.latest_method();
                    method.latest_parameter().as_array();
                }
                ClassState::MethodParameterName => {
                    let method = class_builder.latest_method();
                    method.latest_parameter().with_name(token.lexeme())
                }
                ClassState::MethodParametersEnd => {
                    // No op
                }
                ClassState::MethodBody => {
                    let mut statement_builder = AstStatementBuilder::new(&mut parser, &syntax_errors);
                    statement_builder.build();

                    class_builder
                        .latest_method()
                        .with_statements(statement_builder.statements());
                }
                ClassState::ClassEnd => {}
                ClassState::Eof => {}
            }
        }
    }

    let class = class_builder.build();
    AstResult {
        class,
        syntax_errors: syntax_errors.errors(),
    }
}

fn scope_for(token_type: TokenType) -> AstScope {
    match token_type {
        TokenType::Public => AstScope::Public,
        TokenType::Private => AstScope::Private,
        _ => panic!("Unknown scope {:?}", token_type),
    }
}
