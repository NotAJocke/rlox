use std::io::Write;

use crate::{
    chunk::{Chunk, OpCode},
    compiler,
    value::Value,
};
use anyhow::{Result, bail};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum InterpretError {
    #[error("Compilation error")]
    Compile,
    #[error("Runtime error")]
    Runtime,
}

#[macro_use]
macro_rules! runtime_error {
    ($self: expr, $($arg:tt),*) => {
        $self.runtime_error(format_args!($($arg)*))
    };
}

const STACK_MAX: usize = 256;

#[derive(Debug)]
pub struct VM {
    chunk: Option<Chunk>,
    ip: usize,
    debug: bool,
    stack: Vec<Value>,
}

impl VM {
    pub fn new(debug: bool) -> Self {
        Self {
            chunk: None,
            ip: 0,
            debug,
            stack: Vec::new(),
        }
    }

    fn reset_stack(&mut self) {
        self.stack.clear();
    }

    fn read_byte(self: &mut Self) -> u8 {
        let byte = self
            .chunk
            .as_mut()
            .expect("Chunk shouldn't be none when reading a byte from it")
            .code[self.ip];
        self.ip += 1;
        byte
    }

    fn binary_op(self: &mut Self, op: OpCode) -> Result<()> {
        let (a, b) = match (
            self.peek(1).and_then(Value::as_number),
            self.peek(0).and_then(Value::as_number),
        ) {
            (Some(a), Some(b)) => (a, b),
            _ => {
                runtime_error!(self, "Operands must be numbers.");
                bail!(InterpretError::Runtime)
            }
        };

        self.stack.pop(); // b
        self.stack.pop(); // a

        self.stack.push(match op {
            OpCode::ADD => Value::NUMBER(a + b),
            OpCode::SUBTRACT => Value::NUMBER(a - b),
            OpCode::MULTIPLY => Value::NUMBER(a * b),
            OpCode::DIVIDE => Value::NUMBER(a / b),
            OpCode::GREATER => Value::BOOL(a > b),
            OpCode::LESS => Value::BOOL(a < b),
            _ => unreachable!(),
        });

        Ok(())
    }

    pub fn interpret(self: &mut Self, source: String) -> Result<()> {
        let mut chunk = Chunk::default();

        compiler::compile(source, &mut chunk, self.debug);

        self.chunk = Some(chunk);
        self.ip = 0;

        self.run()?;

        Ok(())
    }

    pub fn run(self: &mut Self) -> Result<()> {
        loop {
            if self.debug {
                print!("          ");
                for item in &self.stack {
                    print!("[ '{:?}' ]", item);
                }
                println!();

                self.chunk
                    .as_mut()
                    .expect("Chunk shouldn't be none when running the vm")
                    .disassemble_instruction(self.ip);
            }

            let byte = self.read_byte();
            let instruction: OpCode = unsafe { std::mem::transmute(byte) };

            match instruction {
                OpCode::CONSTANT => {
                    let byte_index = self.read_byte() as usize;
                    let constant = self
                        .chunk
                        .as_ref()
                        .expect("Chunk shouldn't be none when running the vm")
                        .constants[byte_index];
                    self.stack.push(constant);
                }
                OpCode::NEGATE => {
                    let value = self.peek(0).expect("Stack shouldn't be empty");
                    let Value::NUMBER(v) = value else {
                        runtime_error!(self, "Operand must be a number.");
                        bail!(InterpretError::Runtime)
                    };
                    self.stack.push(Value::NUMBER(-v));
                }
                OpCode::ADD
                | OpCode::SUBTRACT
                | OpCode::MULTIPLY
                | OpCode::DIVIDE
                | OpCode::GREATER
                | OpCode::LESS => self.binary_op(instruction)?,
                OpCode::RETURN => {
                    println!(
                        "'{}'",
                        self.stack.pop().map_or(String::new(), |v| v.to_string())
                    );
                    break;
                }
                OpCode::NIL => self.stack.push(Value::NIL),
                OpCode::TRUE => self.stack.push(Value::BOOL(true)),
                OpCode::FALSE => self.stack.push(Value::BOOL(false)),
                OpCode::NOT => {
                    let Some(value) = self.peek(0) else {
                        runtime_error!(self, "Operand must be a value.");
                        bail!(InterpretError::Runtime)
                    };
                    let result = Value::BOOL(value.is_falsey());
                    self.stack.pop();
                    self.stack.push(result);
                }
                OpCode::EQUAL => {
                    let b = self
                        .stack
                        .pop()
                        .expect("Stack shouldn't be empty for an equal check");
                    let a = self
                        .stack
                        .pop()
                        .expect("Stack shouldn't be empty for an equal check");
                    self.stack.push(Value::BOOL(a == b));
                }
            }
        }

        Ok(())
    }

    fn peek(&self, distance: isize) -> Option<&Value> {
        let idx = self.stack.len().checked_sub(1 + distance as usize)?;
        self.stack.get(idx)
    }

    fn runtime_error(&mut self, args: std::fmt::Arguments<'_>) {
        {
            let mut stderr = std::io::stderr().lock();
            stderr.write_fmt(args).unwrap();
            writeln!(stderr).unwrap();
        }

        let instruction = self
            .ip
            .checked_sub(1)
            .expect("Cannot runtime error if ip=0 ?");
        let line = self
            .chunk
            .as_ref()
            .expect("Cannot have runtime error if no chunk exists")
            .get_line(instruction);

        eprintln!("[line {line}] in script");
        self.reset_stack();
    }
}
