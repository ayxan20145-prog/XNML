use crate::{
    ast::{Expression, Statement},
    token::{Token, Type, Value},
};
use std::{collections::HashMap, mem};

pub struct CodeGenerator {
    pub statements: Vec<Statement>,
    pub variables: HashMap<String, (i32, Type)>,
    pub strings: Vec<Vec<u8>>,
    pub offset: i32,
    pub assembly: String,
}

impl CodeGenerator {
    pub fn new(statements: Vec<Statement>) -> Self {
        Self {
            statements,
            variables: HashMap::new(),
            strings: Vec::new(),
            offset: 0,
            assembly: String::new(),
        }
    }

    pub fn generate_code(&mut self) -> String {
        for stmt in &self.statements {
            if let Statement::Decleration { name, typee, .. } = stmt {
                self.offset += 8;
                self.variables
                    .insert(name.clone(), (self.offset, typee.clone()));
            }
        }

        let stack_size = self.offset;

        self.collect_strings();

        self.assembly.push_str("global _start\n");

        self.assembly.push_str("section .data\n");
        for (i, s) in self.strings.iter().enumerate() {
            let mut parts: Vec<String> = s.iter().map(|b| b.to_string()).collect();
            parts.push("0".to_string()); // null terminator
            self.assembly
                .push_str(&format!("str_{}:\n    db {}\n", i, parts.join(", ")));
        }

        self.assembly.push_str("section .text\n");
        self.assembly.push_str("_start:\n");

        self.assembly.push_str("    push rbp\n");
        self.assembly.push_str("    mov rbp, rsp\n");
        self.assembly
            .push_str(&format!("    sub rsp, {}\n", stack_size));

        let statements = mem::take(&mut self.statements);
        for stmt in statements {
            match stmt {
                Statement::Decleration { name, typee, value } => {
                    self.expression(&value);
                    let (off, _) = self.variables[&name];
                    match typee {
                        Type::Int | Type::Str => self
                            .assembly
                            .push_str(&format!("    mov [rbp - {}], rax\n", off)),
                        Type::Char => self
                            .assembly
                            .push_str(&format!("    mov [rbp - {}], al\n", off)),
                    }
                }
            }
        }

        self.assembly.push_str("    mov rsp, rbp\n");
        self.assembly.push_str("    pop rbp\n");
        self.assembly.push_str("    mov rax, 60\n");
        self.assembly.push_str("    xor rdi, rdi\n");
        self.assembly.push_str("    syscall\n");

        mem::take(&mut self.assembly)
    }

    fn expression(&mut self, expr: &Expression) {
        match expr {
            Expression::Value(Value::Str(bytes)) => {
                let i = self.strings.iter().position(|s| s == bytes).unwrap();
                self.assembly
                    .push_str(&format!("    lea rax, [rel str_{}]\n", i));
            }

            Expression::Value(v) => {
                self.assembly.push_str(&format!("    mov rax, {}\n", v));
            }

            Expression::Variable(name) => {
                let (offset, typee) = self
                    .variables
                    .get(name)
                    .unwrap_or_else(|| panic!("undefined variable: {}", name));
                match typee {
                    Type::Int | Type::Str => self
                        .assembly
                        .push_str(&format!("    mov rax, [rbp - {}]\n", offset)),
                    Type::Char => self
                        .assembly
                        .push_str(&format!("    movzx rax, byte [rbp - {}]\n", offset)),
                }
            }

            Expression::Operation(left, op, right) => {
                self.expression(left);
                self.assembly.push_str("    push rax\n");
                self.expression(right);
                self.assembly.push_str("    mov rcx, rax\n");
                self.assembly.push_str("    pop rax\n");

                match op {
                    Token::Plus => self.assembly.push_str("    add rax, rcx\n"),
                    Token::Minus => self.assembly.push_str("    sub rax, rcx\n"),
                    Token::Star => self.assembly.push_str("    imul rax, rcx\n"),
                    Token::Slash => {
                        self.assembly.push_str("    cqo\n");
                        self.assembly.push_str("    idiv rcx\n");
                    }
                    _ => panic!("how"),
                }
            }
        }
    }

    fn collect_strings(&mut self) {
        for statement in &self.statements {
            if let Statement::Decleration {
                value: Expression::Value(Value::Str(bytes)),
                ..
            } = statement
            {
                if !self.strings.contains(bytes) {
                    self.strings.push(bytes.clone());
                }
            }
        }
    }
}
