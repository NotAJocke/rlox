use crate::value::Value;

#[derive(Debug)]
#[repr(u8)]
pub enum OpCode {
    CONSTANT,
    NIL,
    TRUE,
    FALSE,
    EQUAL,
    GREATER,
    LESS,
    ADD,
    SUBTRACT,
    MULTIPLY,
    DIVIDE,
    NOT,
    NEGATE,
    RETURN,
}

impl Into<u8> for OpCode {
    fn into(self) -> u8 {
        self as u8
    }
}

#[derive(Debug, Default)]
pub struct Chunk {
    pub code: Vec<u8>,
    pub constants: Vec<Value>,
    lines: Vec<(u32, u32)>,
}

impl Chunk {
    pub fn write(self: &mut Self, code: OpCode, line: u32) {
        self.write_constant(code as u8, line);
    }

    pub fn write_constant(self: &mut Self, constant: u8, line: u32) {
        self.code.push(constant as u8);

        match self.lines.last_mut() {
            Some(last) if last.0 == line => {
                last.1 += 1;
            }
            _ => self.lines.push((line, 1)),
        }
    }

    pub fn add_constant(self: &mut Self, value: Value) -> usize {
        let index = self.constants.len();
        self.constants.push(value);

        index
    }

    pub fn get_line(self: &Self, index: usize) -> u32 {
        let mut i = index as u32;

        for &(line, repeat) in &self.lines {
            if i < repeat {
                return line;
            }

            i -= repeat;
        }

        unreachable!();
    }

    pub fn disassemble(self: &Self, name: &str) {
        println!("== {} ==", name);

        let mut offset = 0;
        while offset < self.code.len() {
            offset = self.disassemble_instruction(offset);
        }
    }

    pub fn disassemble_instruction(self: &Self, offset: usize) -> usize {
        print!("{:0>4} ", offset);

        if offset > 0 && self.get_line(offset) == self.get_line(offset - 1) {
            print!("   | ");
        } else {
            print!("{:>4} ", self.get_line(offset));
        }

        let raw_op = self.code[offset];
        let op: OpCode = unsafe { std::mem::transmute(raw_op) };

        match op {
            OpCode::CONSTANT => {
                let constant = self.code[offset + 1];
                println!(
                    "{:<16} {:>4} '{:?}'",
                    "OP_CONSTANT", constant, self.constants[constant as usize]
                );
                offset + 2
            }
            OpCode::RETURN => {
                println!("OP_RETURN");
                offset + 1
            }
            OpCode::ADD => {
                println!("OP_ADD");
                offset + 1
            }
            OpCode::SUBTRACT => {
                println!("OP_SUBTRACT");
                offset + 1
            }
            OpCode::MULTIPLY => {
                println!("OP_MULTIPLY");
                offset + 1
            }
            OpCode::DIVIDE => {
                println!("OP_DIVIDE");
                offset + 1
            }
            OpCode::NEGATE => {
                println!("OP_NEGATE");
                offset + 1
            }
            OpCode::NIL => {
                println!("OP_NIL");
                offset + 1
            }
            OpCode::TRUE => {
                println!("OP_TRUE");
                offset + 1
            }
            OpCode::FALSE => {
                println!("OP_FALSE");
                offset + 1
            }
            OpCode::NOT => {
                println!("OP_NOT");
                offset + 1
            }
            OpCode::EQUAL => {
                println!("OP_EQUAL");
                offset + 1
            }
            OpCode::GREATER => {
                println!("OP_GREATER");
                offset + 1
            }
            OpCode::LESS => {
                println!("OP_LESS");
                offset + 1
            }
        }
    }
}
