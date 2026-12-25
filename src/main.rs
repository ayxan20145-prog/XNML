mod ast;
mod lexer;
mod parser;
mod token;

use lexer::Lexer;
use parser::Parser;

fn main() {
    let mut lexer =
        Lexer::new("<var name=\"opsec_level\">5</var> <var name=\"age\">3 + 1 - 3</var>");
    let tokens = lexer.tokenize();
    let mut parser = Parser::new(tokens);
    let program = parser.parse_program();
    println!("{:#?}", program);
}
