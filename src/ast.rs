use crate::token::Token;

#[derive(Debug, Clone)]
pub enum Statement {
    Decleration { name: String, value: Expression },
}

#[derive(Debug, Clone)]
pub enum Expression {
    Value(i64),
    Operation(Box<Expression>, Token, Box<Expression>),
    Variable(String),
}
