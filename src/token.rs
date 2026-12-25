#[derive(Debug, PartialEq, Clone)]
pub enum Token {
    OpenTag(String),           // <var>
    CloseTag(String),          // </var>
    Attribute(String, String), // name="opsec_level"
    Value(i64),

    Eof,
}
