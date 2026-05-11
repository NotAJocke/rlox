#![allow(unused)]

mod chunk;
mod vm;

use std::path::{Path, PathBuf};

use chunk::*;

use crate::vm::VM;

type Result<T> = core::result::Result<T, Box<dyn std::error::Error>>;

fn repl() {
    let mut input = String::new();

    if let Ok(_) = std::io::stdin().read_line(&mut input) {
        interpret();
    }
}

fn run_file(path: PathBuf) {
    let content = std::fs::read_to_string(path);

    interpret();
}

fn interpret() {}

fn main() {
    let mut args = std::env::args();
    let argc = args.len();

    if argc == 1 {
        repl();
    } else if argc == 2 {
        run_file(PathBuf::from(args.nth(1).unwrap()));
    } else {
        println!("Usage: rlox [path]");
    }
}
