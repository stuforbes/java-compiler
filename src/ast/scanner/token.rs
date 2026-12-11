use crate::ast::scanner::literal::Literal;

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub enum TokenType {
    // Reserved keywords
    Class,
    Public,
    Private,
    Static,
    Return,
    Final,

    // Single character tokens
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    LeftSquareBracket,
    RightSquareBracket,
    // DoubleQuote,
    SemiColon,
    Dot,
    Comma,
    Equal,

    // Literals
    Identifier,
    String,
    Integer,

    // A run of one or more characters the scanner doesn't recognise
    Unrecognised,

    Eof,
}

#[derive(Debug, Copy, Clone)]
#[allow(dead_code)]
pub struct Token<'a> {
    token_type: TokenType,
    lexeme: Option<&'a str>,
    literal: Option<Literal<'a>>,
    start: usize,
    end: usize,
    line: u8,
}

#[allow(dead_code)]
impl<'a> Token<'a> {
    pub(crate) fn empty(token_type: TokenType, position: usize, line: u8) -> Self {
        Self {
            token_type,
            lexeme: None,
            literal: None,
            start: position,
            end: position,
            line,
        }
    }

    pub(crate) fn without_literal(token_type: TokenType, lexeme: &'a str, start: usize, end: usize, line: u8) -> Self {
        Self {
            token_type,
            lexeme: Some(lexeme),
            literal: None,
            start,
            end,
            line,
        }
    }

    pub(crate) fn with_literal(token_type: TokenType, lexeme: &'a str, literal: Literal<'a>, start: usize, end: usize, line: u8) -> Self {
        Self {
            token_type,
            lexeme: Some(lexeme),
            literal: Some(literal),
            start,
            end,
            line,
        }
    }

    pub(crate) fn token_type(&self) -> TokenType {
        self.token_type
    }

    pub(crate) fn lexeme(&self) -> &'a str {
        match self.lexeme {
            Some(l) => l,
            None => panic!("Unavailable for token {:?}", self.token_type)
        }
    }
    
    pub(crate) fn literal(&self) -> &Literal<'a> {
        match &self.literal {
            Some(l) => l,
            None => panic!("Unavailable for token {:?}", self.token_type)
        }
    }
    
    pub(crate) fn start(&self) -> usize {
        self.start
    }

    pub(crate) fn end(&self) -> usize {
        self.end
    }

    pub(crate) fn line(&self) -> u8 {
        self.line
    }
}
