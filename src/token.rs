use std::fmt;

#[derive(Debug, PartialEq, Clone)]
pub enum Token {
    OpenTag(String),           // <var>
    CloseTag(String),          // </var>
    Attribute(String, String), // name="opsec_level"
    Value(Value),
    Name(String),
    Comment(String), // <!-- -->

    Plus,
    Minus,
    Star,
    Slash,

    Eof,
}

#[derive(Debug, Clone)]
pub enum Type {
    Int,
    Char,
    Str,
}

#[derive(Debug, PartialEq, Clone)]
pub enum Value {
    Int(i32),
    Char(u8),
    Str(Vec<u8>),
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Int(v) => write!(f, "{}", v),
            Value::Char(v) => write!(f, "{}", v),
            Value::Str(_) => unreachable!(),
        }
    }
}
