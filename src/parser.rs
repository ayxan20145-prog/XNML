use crate::{
    ast::{Expression, Statement},
    token::{Token, Type},
};

pub struct Parser {
    pub tokens: Vec<Token>,
    pub position: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        let tokens = tokens
            .into_iter()
            .filter(|t| !matches!(t, Token::Comment(_)))
            .collect();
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

        let typee = match self.current() {
            Token::Attribute(attr_name, name) if attr_name == "type" => {
                self.advance();
                match name.as_str() {
                    "int" => Type::Int,
                    "char" => Type::Char,
                    "str" => Type::Str,
                    other => panic!("unknown type: {}", other),
                }
            }
            _ => panic!("expected type"),
        };

        let value = self.parse_expression();

        match self.current() {
            Token::CloseTag(s) if s == "var" => self.advance(),
            _ => panic!("unclosed tag"),
        }

        Statement::Decleration { name, typee, value }
    }

    fn parse_expression(&mut self) -> Expression {
        let mut left = match self.current() {
            Token::Value(v) => {
                self.advance();
                Expression::Value(v)
            }

            Token::Name(n) => {
                self.advance();
                Expression::Variable(n)
            }

            _ => panic!("expected value"),
        };

        loop {
            let op = match self.current() {
                Token::Plus | Token::Minus | Token::Star | Token::Slash => {
                    let op = self.current();
                    self.advance();
                    op
                }

                _ => break,
            };

            let right = match self.current() {
                Token::Value(v) => {
                    self.advance();
                    Expression::Value(v)
                }

                Token::Name(n) => {
                    self.advance();
                    Expression::Variable(n)
                }

                _ => panic!("expected value"),
            };

            left = Expression::Operation(Box::new(left), op, Box::new(right))
        }

        left
    }

    pub fn parse_program(&mut self) -> Vec<Statement> {
        let mut statements = Vec::new();

        while self.current() != Token::Eof {
            statements.push(self.parse_statement());
        }

        statements
    }
}
