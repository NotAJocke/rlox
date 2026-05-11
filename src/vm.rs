use crate::chunk::{Chunk, OpCode};

#[derive(Debug)]
pub enum VmError {
    Compile,
    Runtime,
}

pub type Result<R> = core::result::Result<R, VmError>;

const STACK_MAX: usize = 256;

#[derive(Debug)]
pub struct VM<'a> {
    chunk: &'a Chunk,
    ip: usize,
    debug: bool,
    stack: Vec<f32>,
}

impl<'a> VM<'a> {
    pub fn new(chunk: &'a Chunk, debug: bool) -> Self {
        Self {
            chunk,
            ip: 0,
            debug,
            stack: Vec::new(),
        }
    }

    pub fn load_chunk(self: &mut Self, chunk: &'a Chunk) {
        self.chunk = chunk;
        self.ip = 0;
        self.stack = Vec::new();
    }

    fn read_byte(self: &mut Self) -> u8 {
        let byte = self.chunk.code[self.ip];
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

    pub fn interpret(self: &mut Self) -> Result<()> {
        loop {
            if self.debug {
                print!("          ");
                for item in &self.stack {
                    print!("[ '{:?}' ]", item);
                }
                println!();

                self.chunk.disassemble_instruction(self.ip);
            }

            let byte = self.read_byte();
            let instruction: OpCode = unsafe { std::mem::transmute(byte) };

            match instruction {
                OpCode::CONSTANT => {
                    let constant = self.chunk.constants[self.read_byte() as usize];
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
