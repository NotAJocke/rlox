#[derive(Debug, Clone, Copy)]
pub struct Token {
    pub kind: TokenKind,
    pub start: usize,
    pub length: u32,
    pub line: u32,
}

#[derive(Debug, Clone, Copy)]
#[allow(non_camel_case_types)]
pub enum TokenKind {
    LEFT_PAREN,
    RIGHT_PAREN,
    LEFT_BRACE,
    RIGHT_BRACE,
    COMMA,
    DOT,
    MINUS,
    PLUS,
    SEMICOLON,
    SLASH,
    STAR,
    // One or two character tokens.
    BANG,
    BANG_EQUAL,
    EQUAL,
    EQUAL_EQUAL,
    GREATER,
    GREATER_EQUAL,
    LESS,
    LESS_EQUAL,
    // Literals.
    IDENTIFIER,
    STRING,
    NUMBER,
    // Keywords.
    AND,
    CLASS,
    ELSE,
    FALSE,
    FOR,
    FUN,
    IF,
    NIL,
    OR,
    PRINT,
    RETURN,
    SUPER,
    THIS,
    TRUE,
    VAR,
    WHILE,

    ERROR(&'static str),
    EOF,
}

#[derive(Default, Debug)]
pub struct Scanner {
    start: usize,
    current: usize,
    line: u32,
    pub source: Vec<u8>,
}

impl Scanner {
    pub fn new(source: String) -> Self {
        Self {
            source: source.into_bytes(),
            line: 1,
            ..Default::default()
        }
    }

    pub fn scan_token(&mut self) -> Token {
        self.skip_whitespace();
        self.start = self.current;

        if self.is_at_end() {
            return self.make_token(TokenKind::EOF);
        }

        let c = self.advance();

        if c.is_ascii_alphabetic() || c == b'_' {
            return self.scan_identifier();
        }
        if c.is_ascii_digit() {
            return self.scan_number();
        }

        let token = match c {
            b'(' => Some(self.make_token(TokenKind::LEFT_PAREN)),
            b')' => Some(self.make_token(TokenKind::RIGHT_PAREN)),
            b'{' => Some(self.make_token(TokenKind::LEFT_BRACE)),
            b'}' => Some(self.make_token(TokenKind::RIGHT_BRACE)),
            b';' => Some(self.make_token(TokenKind::SEMICOLON)),
            b',' => Some(self.make_token(TokenKind::COMMA)),
            b'.' => Some(self.make_token(TokenKind::DOT)),
            b'-' => Some(self.make_token(TokenKind::MINUS)),
            b'+' => Some(self.make_token(TokenKind::PLUS)),
            b'/' => Some(self.make_token(TokenKind::SLASH)),
            b'*' => Some(self.make_token(TokenKind::STAR)),
            b'!' => {
                if let Some(b'=') = self.peek() {
                    self.advance();
                    Some(self.make_token(TokenKind::BANG_EQUAL))
                } else {
                    Some(self.make_token(TokenKind::BANG))
                }
            }
            b'=' => {
                if let Some(b'=') = self.peek() {
                    self.advance();
                    Some(self.make_token(TokenKind::EQUAL_EQUAL))
                } else {
                    Some(self.make_token(TokenKind::EQUAL))
                }
            }
            b'<' => {
                if let Some(b'=') = self.peek() {
                    self.advance();
                    Some(self.make_token(TokenKind::LESS_EQUAL))
                } else {
                    Some(self.make_token(TokenKind::LESS))
                }
            }
            b'>' => {
                if let Some(b'=') = self.peek() {
                    self.advance();
                    Some(self.make_token(TokenKind::GREATER_EQUAL))
                } else {
                    Some(self.make_token(TokenKind::GREATER))
                }
            }
            b'"' => Some(self.scan_string()),

            _ => None,
        };

        token.unwrap_or_else(|| self.make_error_token("Unexpected character."))
    }

    fn skip_whitespace(&mut self) {
        loop {
            let c = self.peek();
            match c {
                Some(b' ') | Some(b'\r') | Some(b'\t') => {
                    self.advance();
                }
                Some(b'\n') => {
                    self.line += 1;
                    self.advance();
                }
                Some(b'/') => {
                    if let Some(b'/') = self.peek_next() {
                        while self.peek() != Some(b'\n') && !self.is_at_end() {
                            self.advance();
                        }
                    } else {
                        return;
                    }
                }
                _ => return,
            }
        }
    }

    fn advance(&mut self) -> u8 {
        self.current += 1;
        self.source[self.current - 1]
    }

    fn peek(&self) -> Option<u8> {
        if self.is_at_end() {
            return None;
        }
        Some(self.source[self.current])
    }

    fn peek_next(&self) -> Option<u8> {
        if self.current + 1 >= self.source.len() {
            return None;
        }
        Some(self.source[self.current + 1])
    }

    fn is_at_end(&self) -> bool {
        self.current >= self.source.len()
    }

    fn make_token(&self, r#type: TokenKind) -> Token {
        Token {
            kind: r#type,
            start: self.start,
            length: (self.current - self.start) as u32,
            line: self.line,
        }
    }

    fn make_error_token(&self, message: &'static str) -> Token {
        self.make_token(TokenKind::ERROR(message))
    }

    fn scan_string(&mut self) -> Token {
        while self.peek() != Some(b'"') && !self.is_at_end() {
            if self.peek() == Some(b'\n') {
                self.line += 1;
            }
            self.advance();
        }

        if self.is_at_end() {
            return self.make_error_token("Unterminated string.");
        }

        self.advance();
        self.make_token(TokenKind::STRING)
    }

    fn scan_number(&mut self) -> Token {
        self.consume_digits();

        if self.peek() == Some(b'.')
            && let Some(n) = self.peek_next()
            && n.is_ascii_digit()
        {
            self.advance();

            self.consume_digits();
        }

        self.make_token(TokenKind::NUMBER)
    }

    fn consume_digits(&mut self) {
        while let Some(n) = self.peek()
            && n.is_ascii_digit()
        {
            self.advance();
        }
    }

    fn scan_identifier(&mut self) -> Token {
        while let Some(x) = self.peek()
            && (x.is_ascii_alphabetic() || x.is_ascii_digit() || x == b'_')
        {
            self.advance();
        }

        self.make_token(self.identifier_type())
    }

    fn identifier_type(&self) -> TokenKind {
        match self.source[self.start] {
            b'a' => self.check_keyword(1, 2, b"nd", TokenKind::AND),
            b'c' => self.check_keyword(1, 4, b"lass", TokenKind::CLASS),
            b'e' => self.check_keyword(1, 3, b"lse", TokenKind::ELSE),
            b'f' => {
                if self.current - self.start > 1 {
                    match self.source[self.start + 1] {
                        b'a' => self.check_keyword(2, 3, b"lse", TokenKind::FALSE),
                        b'o' => self.check_keyword(2, 1, b"r", TokenKind::FOR),
                        b'u' => self.check_keyword(2, 1, b"n", TokenKind::FUN),
                        _ => TokenKind::IDENTIFIER,
                    }
                } else {
                    TokenKind::IDENTIFIER
                }
            }
            b'i' => self.check_keyword(1, 1, b"f", TokenKind::IF),
            b'n' => self.check_keyword(1, 2, b"il", TokenKind::NIL),
            b'o' => self.check_keyword(1, 1, b"r", TokenKind::OR),
            b'p' => self.check_keyword(1, 4, b"rint", TokenKind::PRINT),
            b'r' => self.check_keyword(1, 5, b"eturn", TokenKind::RETURN),
            b's' => self.check_keyword(1, 4, b"uper", TokenKind::SUPER),
            b't' => {
                if self.current - self.start > 1 {
                    match self.source[self.start + 1] {
                        b'h' => self.check_keyword(2, 2, b"is", TokenKind::THIS),
                        b'r' => self.check_keyword(2, 2, b"ue", TokenKind::TRUE),
                        _ => TokenKind::IDENTIFIER,
                    }
                } else {
                    TokenKind::IDENTIFIER
                }
            }
            b'v' => self.check_keyword(1, 2, b"ar", TokenKind::VAR),
            b'w' => self.check_keyword(1, 4, b"hile", TokenKind::WHILE),
            _ => TokenKind::IDENTIFIER,
        }
    }

    fn check_keyword(
        &self,
        start: usize,
        length: usize,
        rest: &[u8],
        r#type: TokenKind,
    ) -> TokenKind {
        let total_len = start + length;

        if self.current - self.start == total_len {
            if &self.source[self.start + start..self.start + total_len] == rest {
                return r#type;
            }
        }

        TokenKind::IDENTIFIER
    }
}
