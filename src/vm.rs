use crate::{
    chunk::{Chunk, OpCode},
    compiler,
};
use anyhow::Result;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum InterpretError {
    #[error("Compilation error")]
    Compile,
    #[error("Runtime error")]
    Runtime,
}

const STACK_MAX: usize = 256;

#[derive(Debug)]
pub struct VM {
    chunk: Option<Chunk>,
    ip: usize,
    debug: bool,
    stack: Vec<f32>,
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

    fn read_byte(self: &mut Self) -> u8 {
        let byte = self
            .chunk
            .as_mut()
            .expect("Chunk shouldn't be none when reading a byte from it")
            .code[self.ip];
        self.ip += 1;
        byte
    }

    fn binary_op(self: &mut Self, op: OpCode) {
        let b = self.stack.pop().expect("Stack shouldn't be empty");
        let a = self.stack.pop().expect("Stack shouldn't be empty");

        match op {
            OpCode::ADD => self.stack.push(a + b),
            OpCode::SUBTRACT => self.stack.push(a - b),
            OpCode::MULTIPLY => self.stack.push(a * b),
            OpCode::DIVIDE => self.stack.push(a / b),
            _ => unreachable!(),
        }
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
                        .as_mut()
                        .expect("Chunk shouldn't be none when running the vm")
                        .constants[byte_index];
                    self.stack.push(constant);
                }
                OpCode::NEGATE => {
                    let value = self.stack.pop().expect("Stack shouldn't be empty");
                    self.stack.push(-value);
                }
                OpCode::ADD | OpCode::SUBTRACT | OpCode::MULTIPLY | OpCode::DIVIDE => {
                    self.binary_op(instruction)
                }
                OpCode::RETURN => {
                    println!("'{:?}'", self.stack.pop());
                    break;
                }
            }
        }

        Ok(())
    }
}
