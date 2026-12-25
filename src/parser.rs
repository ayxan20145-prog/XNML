use crate::{ast::Statement, token::Token};

pub struct Parser {
    pub tokens: Vec<Token>,
    pub position: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            position: 0,
        }
    }

    fn current(&self) -> Token {
        self.tokens[self.position].clone()
    }

    fn advance(&mut self) {
        self.position += 1;
    }

    fn parse_statement(&mut self) -> Statement {
        match self.current() {
            Token::OpenTag(s) if s == "var" => self.parse_decleration(),
            other => panic!("expected statement found {:?}", other),
        }
    }

    fn parse_decleration(&mut self) -> Statement {
        self.advance();

        let name = match self.current() {
            Token::Attribute(attr_name, name) if attr_name == "name" => {
                self.advance();
                name
            }
            _ => panic!("expected name"),
        };

        let value = match self.current() {
            Token::Value(v) => {
                self.advance();
                v
            }
            _ => panic!("expected value"),
        };

        match self.current() {
            Token::CloseTag(s) if s == "var" => self.advance(),
            _ => panic!("unclosed tag"),
        }

        Statement::Decleration { name, value }
    }

    pub fn parse_program(&mut self) -> Vec<Statement> {
        let mut statements = Vec::new();

        while self.current() != Token::Eof {
            statements.push(self.parse_statement());
        }

        statements
    }
}
