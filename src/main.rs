#[derive(Debug)]
enum Token {
    OpenTag(String),           // <var>
    CloseTag(String),          // </var>
    Attribute(String, String), // name="opsec_level"
    Value(i64),

    Eof,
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
}

fn main() {
    let mut lexer = Lexer::new("<var name=\"opsec_level\">5</var>");
    println!("{:?}", lexer.current());
    lexer.advance();
    println!("{:?}", lexer.current());
}
