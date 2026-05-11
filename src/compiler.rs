use crate::scanner::{Scanner, Token, TokenType};

pub fn compile(source: String) {
    let mut scanner = Scanner::new(source);
    let mut line = -1;

    loop {
        let token: Token = scanner.scan_token();

        if token.line != line {
            print!("{:>4} ", token.line);
            line = token.line;
        } else {
            print!("   | ");
        }

        println!(
            "{:>2?} '{}'",
            token.r#type,
            String::from_utf8_lossy(
                &scanner.source[token.start..token.start + token.length as usize]
            )
        );

        if let TokenType::EOF = token.r#type {
            break;
        }
    }
}
