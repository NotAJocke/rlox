use crate::{
    chunk::{Chunk, OpCode},
    scanner::{Scanner, Token, TokenKind},
    value::Value,
    vm::InterpretError,
};
use anyhow::{Result, bail};

pub fn compile(source: String, chunk: &mut Chunk, debug: bool) -> Result<()> {
    let mut scanner = Scanner::new(source);
    let start_token = scanner.scan_token();
    let mut parser = Parser::new(chunk, &mut scanner, start_token);

    parser.expression();
    parser.consume(TokenKind::EOF, "Expect end of expression.");

    parser.end(debug);

    if parser.had_error {
        bail!(InterpretError::Compile);
    }

    Ok(())
}

#[derive(Copy, Clone, PartialEq, PartialOrd)]
enum Precedence {
    NONE,
    ASSIGNMENT, // =
    OR,         // or
    AND,        // and
    EQUALITY,   // == !=
    COMPARISON, // < > <= >=
    TERM,       // + -
    FACTOR,     // * /
    UNARY,      // ! -
    CALL,       // . ()
    PRIMARY,
}

impl Precedence {
    fn next(self) -> Option<Self> {
        match self {
            Self::NONE => Some(Self::ASSIGNMENT),
            Self::ASSIGNMENT => Some(Self::OR),
            Self::OR => Some(Self::AND),
            Self::AND => Some(Self::EQUALITY),
            Self::EQUALITY => Some(Self::COMPARISON),
            Self::COMPARISON => Some(Self::TERM),
            Self::TERM => Some(Self::FACTOR),
            Self::FACTOR => Some(Self::UNARY),
            Self::UNARY => Some(Self::CALL),
            Self::CALL => Some(Self::PRIMARY),
            Self::PRIMARY => None,
        }
    }
}

type ParseFn = fn(&mut Parser);

struct ParseRule {
    prefix: Option<ParseFn>,
    infix: Option<ParseFn>,
    precedence: Precedence,
}

const NULL_RULE: ParseRule = ParseRule {
    prefix: None,
    infix: None,
    precedence: Precedence::NONE,
};

const NUMBER_RULE: ParseRule = ParseRule {
    prefix: Some(wrap_number),
    infix: None,
    precedence: Precedence::NONE,
};

const GROUPING_RULE: ParseRule = ParseRule {
    prefix: Some(wrap_grouping),
    infix: None,
    precedence: Precedence::NONE,
};

const UNARY_RULE: ParseRule = ParseRule {
    prefix: Some(wrap_unary),
    infix: Some(wrap_binary),
    precedence: Precedence::TERM,
};

const PLUS_RULE: ParseRule = ParseRule {
    prefix: None,
    infix: Some(wrap_binary),
    precedence: Precedence::TERM,
};

const MINUS_RULE: ParseRule = ParseRule {
    prefix: Some(wrap_unary),
    infix: Some(wrap_binary),
    precedence: Precedence::TERM,
};

const SLASH_RULE: ParseRule = ParseRule {
    prefix: None,
    infix: Some(wrap_binary),
    precedence: Precedence::FACTOR,
};

const STAR_RULE: ParseRule = ParseRule {
    prefix: None,
    infix: Some(wrap_binary),
    precedence: Precedence::FACTOR,
};

// TRUE - FALSE - NIL
const BOOL_RULE: ParseRule = ParseRule {
    prefix: Some(wrap_literal),
    infix: None,
    precedence: Precedence::NONE,
};

const BANG_RULE: ParseRule = ParseRule {
    prefix: Some(wrap_unary),
    infix: None,
    precedence: Precedence::NONE,
};

const EQUALITY_RULE: ParseRule = ParseRule {
    prefix: None,
    infix: Some(wrap_binary),
    precedence: Precedence::EQUALITY,
};

const COMPARAISON_RULE: ParseRule = ParseRule {
    prefix: None,
    infix: Some(wrap_binary),
    precedence: Precedence::COMPARISON,
};

fn wrap_number(p: &mut Parser) {
    p.number();
}

fn wrap_grouping(p: &mut Parser) {
    p.grouping();
}

fn wrap_unary(p: &mut Parser) {
    p.unary();
}

fn wrap_binary(p: &mut Parser) {
    p.binary();
}

fn wrap_literal(p: &mut Parser) {
    p.literal();
}

fn get_rule(kind: TokenKind) -> &'static ParseRule {
    match kind {
        TokenKind::LEFT_PAREN => &GROUPING_RULE,
        TokenKind::MINUS => &MINUS_RULE,
        TokenKind::PLUS => &PLUS_RULE,
        TokenKind::SLASH => &SLASH_RULE,
        TokenKind::STAR => &STAR_RULE,
        TokenKind::NUMBER => &NUMBER_RULE,
        TokenKind::TRUE | TokenKind::FALSE | TokenKind::NIL => &BOOL_RULE,
        TokenKind::BANG => &BANG_RULE,
        TokenKind::BANG_EQUAL | TokenKind::EQUAL_EQUAL => &EQUALITY_RULE,
        TokenKind::GREATER | TokenKind::GREATER_EQUAL | TokenKind::LESS | TokenKind::LESS_EQUAL => {
            &COMPARAISON_RULE
        }
        _ => &NULL_RULE,
    }
}

struct Parser<'a, 'b> {
    current: Token,
    previous: Token,
    chunk: &'a mut Chunk,
    scanner: &'b mut Scanner,
    pub had_error: bool,
    panic_mode: bool,
}

impl<'a, 'b> Parser<'a, 'b> {
    pub fn new(chunk: &'a mut Chunk, scanner: &'b mut Scanner, start_token: Token) -> Self {
        Self {
            current: start_token,
            previous: start_token,
            chunk,
            scanner,
            had_error: false,
            panic_mode: false,
        }
    }

    pub fn end(&mut self, debug: bool) {
        self.emit_return();

        if debug && !self.had_error {
            self.chunk.disassemble("code");
        }
    }

    // HELPERS \\

    fn emit_return(&mut self) {
        self.emit_byte(OpCode::RETURN);
    }

    pub fn advance(&mut self) {
        self.previous = self.current;
        self.current = self.scanner.scan_token();

        loop {
            match self.current.kind {
                TokenKind::ERROR(e) => {
                    self.error_at_current(e);
                    self.current = self.scanner.scan_token();
                }
                _ => break,
            }
        }
    }

    pub fn consume(&mut self, kind: TokenKind, message: &'static str) {
        if matches!(self.current.kind, kind) {
            self.advance();
            return;
        }

        self.error_at_current(message);
    }

    fn error_at_current(&mut self, message: &'static str) {
        self.error_at(&self.current.clone(), message);
    }

    fn error(&mut self, message: &'static str) {
        self.error_at(&self.previous.clone(), message);
    }

    fn error_at(&mut self, token: &Token, message: &'static str) {
        if self.panic_mode {
            return;
        }
        self.panic_mode = true;

        eprint!("[line {}] Error", token.line);

        match token.kind {
            TokenKind::EOF => eprint!(" at end"),
            TokenKind::ERROR(_) => {}
            _ => {
                eprint!(
                    " at '{}'",
                    String::from_utf8_lossy(
                        &self.scanner.source[token.start..token.start + token.length as usize]
                    )
                )
            }
        }

        eprintln!(": {message}");
        self.had_error = true;
    }

    fn emit_byte(&mut self, byte: impl Into<u8>) {
        self.chunk.write_constant(byte.into(), self.previous.line);
    }

    fn emit_bytes(&mut self, b1: impl Into<u8>, b2: impl Into<u8>) {
        self.emit_byte(b1);
        self.emit_byte(b2);
    }

    fn emit_constant(&mut self, value: Value) {
        let constant = self.make_constant(value);
        self.emit_bytes(OpCode::CONSTANT, constant);
    }

    fn make_constant(&mut self, value: Value) -> u8 {
        let constant = self.chunk.add_constant(value);
        if constant > u8::MAX as usize {
            self.error("Too many constants in one chunk.");
            return 0;
        }

        return constant as u8;
    }

    // PARSER METHODS \\
    pub fn expression(&mut self) {
        self.parse_precedence(Precedence::ASSIGNMENT);
    }

    fn number(&mut self) {
        let value: f32 = String::from_utf8_lossy(
            &self.scanner.source
                [self.previous.start..self.previous.start + self.previous.length as usize],
        )
        .parse()
        .unwrap();
        self.emit_constant(Value::NUMBER(value));
    }

    fn grouping(&mut self) {
        self.expression();
        self.consume(TokenKind::RIGHT_PAREN, "Expect ')' after expression.");
    }

    fn unary(&mut self) {
        let op_kind = self.previous.kind;

        self.parse_precedence(Precedence::UNARY);

        match op_kind {
            TokenKind::BANG => self.emit_byte(OpCode::NOT),
            TokenKind::MINUS => self.emit_byte(OpCode::NEGATE),
            _ => unreachable!(),
        }
    }

    fn binary(&mut self) {
        let op_kind = self.previous.kind;
        let rule = get_rule(op_kind);
        let next_precedence = rule
            .precedence
            .next()
            .expect("binary() only runs for infix rules; precedence must have a next");
        self.parse_precedence(next_precedence);

        match op_kind {
            TokenKind::BANG_EQUAL => self.emit_bytes(OpCode::EQUAL, OpCode::NOT),
            TokenKind::EQUAL_EQUAL => self.emit_byte(OpCode::EQUAL),
            TokenKind::GREATER => self.emit_byte(OpCode::GREATER),
            TokenKind::GREATER_EQUAL => self.emit_bytes(OpCode::LESS, OpCode::NOT),
            TokenKind::LESS => self.emit_byte(OpCode::LESS),
            TokenKind::LESS_EQUAL => self.emit_bytes(OpCode::GREATER, OpCode::NOT),
            TokenKind::PLUS => self.emit_byte(OpCode::ADD),
            TokenKind::MINUS => self.emit_byte(OpCode::SUBTRACT),
            TokenKind::STAR => self.emit_byte(OpCode::MULTIPLY),
            TokenKind::SLASH => self.emit_byte(OpCode::DIVIDE),
            _ => unreachable!(),
        }
    }

    fn literal(&mut self) {
        match self.previous.kind {
            TokenKind::FALSE => self.emit_byte(OpCode::FALSE),
            TokenKind::TRUE => self.emit_byte(OpCode::TRUE),
            TokenKind::NIL => self.emit_byte(OpCode::NIL),
            _ => unreachable!(),
        }
    }

    fn parse_precedence(&mut self, precedence: Precedence) {
        self.advance();
        let prefix = get_rule(self.previous.kind).prefix;
        match prefix {
            Some(p) => p(self),
            None => {
                self.error("Expect expression.");
                return;
            }
        }

        while get_rule(self.current.kind).precedence >= precedence {
            self.advance();
            let infix = get_rule(self.previous.kind).infix;
            match infix {
                Some(i) => i(self),
                None => unreachable!(),
            }
        }
    }
}
