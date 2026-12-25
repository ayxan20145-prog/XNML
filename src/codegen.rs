use crate::ast::Statement;

pub struct CodeGenerator {
    pub statements: Vec<Statement>,
    pub assembly: String,
}

impl CodeGenerator {
    pub fn new(statements: Vec<Statement>) -> Self {
        Self {
            statements,
            assembly: String::new(),
        }
    }

    pub fn generate_code(&mut self) -> String {
        self.assembly.push_str("global _start\n");
        self.assembly.push_str("section .text\n");
        self.assembly.push_str("_start:\n");

        self.assembly.push_str("    mov rax, 60\n");
        self.assembly.push_str("    xor rdi, rdi\n");
        self.assembly.push_str("    syscall\n");

        self.assembly.clone()
    }
}
