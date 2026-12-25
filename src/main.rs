mod ast;
mod codegen;
mod lexer;
mod parser;
mod token;

use codegen::CodeGenerator;
use lexer::Lexer;
use parser::Parser;
use std::fs;

fn main() {
    let mut lexer =
        Lexer::new("<var name=\"opsec_level\">5</var> <var name=\"age\">3 + 1 - 3</var>");
    let tokens = lexer.tokenize();
    let mut parser = Parser::new(tokens);
    let statements = parser.parse_program();
    let mut code_generator = CodeGenerator::new(statements);
    let assembly = code_generator.generate_code();
    fs::write("output.asm", assembly).unwrap();
}
