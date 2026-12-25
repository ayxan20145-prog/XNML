use crate::Token::{CloseTag, OpenTag};

#[derive(Debug, PartialEq, Clone)]
enum Token {
    OpenTag(String),           // <var>
    CloseTag(String),          // </var>
    Attribute(String, String), // name="opsec_level"
    Value(i64),

    Eof,
}

#[derive(Debug)]
enum Statement {
    Decleration { name: String, value: i64 },
}

struct Lexer {
    source: Vec<char>,
    position: usize,
}

impl Lexer {
    fn new(source: &str) -> Self {
        Self {
            source: source.chars().collect(),
            position: 0,
        }
    }

    fn current(&self) -> Option<char> {
        self.source.get(self.position).copied()
    }

    fn advance(&mut self) {
        self.position += 1;
    }

    fn next_token(&mut self) -> Token {
        loop {
            match self.current() {
                Some(c) if c.is_whitespace() => {
                    self.advance();
                }
                _ => break,
            }
        }

        match self.current() {
            None => Token::Eof,

            Some('<') => {
                let mut is_close_tag = false;
                self.advance();
                if self.current() == Some('/') {
                    self.advance();
                    is_close_tag = true;
                }
                let mut name = String::new();
                while self.current() != Some(' ') && self.current() != Some('>') {
                    name.push(self.current().unwrap());
                    self.advance();
                }
                if self.current() == Some('>') {
                    self.advance();
                }
                if is_close_tag {
                    CloseTag(name)
                } else {
                    OpenTag(name)
                }
            }

            Some(c) if c.is_alphabetic() => {
                let mut attr_name = String::new();
                let mut name = String::new();

                loop {
                    match self.current() {
                        Some(c) if c.is_alphanumeric() || c == '_' => {
                            attr_name.push(c);
                            self.advance();
                        }
                        _ => break,
                    }
                }

                match self.current() {
                    Some('=') => self.advance(),
                    _ => panic!("error message"),
                }

                match self.current() {
                    Some('"') => self.advance(),
                    _ => panic!("error message2"),
                }

                loop {
                    match self.current() {
                        Some(c) if c.is_alphanumeric() || c == '_' => {
                            name.push(c);
                            self.advance();
                        }
                        _ => break,
                    }
                }

                match self.current() {
                    Some('"') => self.advance(),
                    _ => panic!("error message 3"),
                }

                if self.current() == Some('>') {
                    self.advance();
                }

                Token::Attribute(attr_name, name)
            }

            Some(c) if c.is_ascii_digit() => {
                let mut number = String::new();

                loop {
                    match self.current() {
                        Some(c) if c.is_ascii_digit() => {
                            number.push(c);
                            self.advance();
                        }
                        _ => break,
                    }
                }

                Token::Value(number.parse().unwrap())
            }
            Some(c) => {
                panic!("unexpected char: {}", c);
            }
        }
    }

    fn tokenize(&mut self) -> Vec<Token> {
        let mut tokens = Vec::new();

        loop {
            let token = self.next_token();

            if token == Token::Eof {
                tokens.push(Token::Eof);
                break;
            }

            tokens.push(token)
        }

        tokens
    }
}

struct Parser {
    tokens: Vec<Token>,
    position: usize,
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Self {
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

    fn parse_program(&mut self) -> Vec<Statement> {
        let mut statements = Vec::new();

        while self.current() != Token::Eof {
            statements.push(self.parse_statement());
        }

        statements
    }
}

fn main() {
    let mut lexer = Lexer::new("<var name=\"opsec_level\">5</var> <var name=\"age\">3</var>");
    let tokens = lexer.tokenize();
    let mut parser = Parser::new(tokens);
    let program = parser.parse_program();
    println!("{:#?}", program);
}
