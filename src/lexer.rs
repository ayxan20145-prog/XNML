use crate::token::{Token, Value};

pub struct Lexer {
    pub source: Vec<char>,
    pub position: usize,
}

impl Lexer {
    pub fn new(source: &str) -> Self {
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

            Some('+') => {
                self.advance();
                Token::Plus
            }

            Some('-') => {
                self.advance();
                Token::Minus
            }

            Some('*') => {
                self.advance();
                Token::Star
            }

            Some('/') => {
                self.advance();
                Token::Slash
            }

            Some('<') => {
                if self.starts_with("<!--") {
                    self.advance(); // <
                    self.advance(); // !
                    self.advance(); // -
                    self.advance(); // -

                    let mut comment = String::new();
                    while !self.starts_with("-->") {
                        match self.current() {
                            None => panic!("unterminated comment"),
                            Some(c) => {
                                comment.push(c);
                                self.advance();
                            }
                        }
                    }
                    self.advance(); // -
                    self.advance(); // -
                    self.advance(); // >

                    Token::Comment(comment)
                } else {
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
                        Token::CloseTag(name)
                    } else {
                        Token::OpenTag(name)
                    }
                }
            }

            Some('\'') => {
                self.advance();

                let byte = match self.current() {
                    None => panic!("unterminated char"),
                    Some('\\') => {
                        self.advance();
                        let esc = self.current().expect("unterminated escape");
                        self.advance();
                        match esc {
                            'n' => b'\n',
                            't' => b'\t',
                            'r' => b'\r',
                            '0' => 0,
                            '\\' => b'\\',
                            '\'' => b'\'',
                            other => panic!("unknown escape: \\{}", other),
                        }
                    }
                    Some(c) => {
                        self.advance();
                        let cp = c as u32;
                        if cp > 255 {
                            panic!("error message");
                        }
                        cp as u8
                    }
                };

                match self.current() {
                    Some('\'') => {
                        self.advance();
                        Token::Value(Value::Char(byte))
                    }
                    _ => panic!("expected closing quote"),
                }
            }

            Some('"') => {
                self.advance();
                let mut bytes = Vec::new();
                loop {
                    match self.current() {
                        None => panic!("unterminated string"),
                        Some('"') => {
                            self.advance();
                            break;
                        }
                        Some('\\') => {
                            self.advance();
                            let esc = self.current().expect("unterminated escape in string");
                            self.advance();
                            bytes.push(match esc {
                                'n' => b'\n',
                                't' => b'\t',
                                'r' => b'\r',
                                '0' => 0,
                                '\\' => b'\\',
                                '"' => b'"',
                                '\'' => b'\'',
                                other => panic!("unknown escape: \\{}", other),
                            });
                        }
                        Some(c) => {
                            self.advance();
                            if c as u32 > 255 {
                                panic!("error message but string");
                            }
                            bytes.push(c as u8);
                        }
                    }
                }
                Token::Value(Value::Str(bytes))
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
                    _ => return Token::Name(attr_name),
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

                Token::Value(Value::Int(number.parse().unwrap()))
            }
            Some(c) => {
                panic!("unexpected char: {}", c);
            }
        }
    }

    pub fn tokenize(&mut self) -> Vec<Token> {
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

    fn starts_with(&self, s: &str) -> bool {
        s.chars()
            .enumerate()
            .all(|(i, c)| self.source.get(self.position + i) == Some(&c))
    }
}
