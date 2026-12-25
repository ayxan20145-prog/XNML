#[derive(Debug)]
pub enum Statement {
    Decleration { name: String, value: i64 },
}
