use crate::token::{Token, Type, Value};

#[derive(Debug, Clone)]
pub enum Statement {
    Decleration {
        name: String,
        typee: Type,
        value: Expression,
    },
}

#[derive(Debug, Clone)]
pub enum Expression {
    Value(Value),
    Operation(Box<Expression>, Token, Box<Expression>),
    Variable(String),
}
