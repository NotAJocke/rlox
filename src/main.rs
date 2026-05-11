#![allow(unused)]

mod chunk;
mod compiler;
mod scanner;
mod vm;

use std::{
    io::Write,
    path::{Path, PathBuf},
};

use chunk::*;

use crate::vm::VM;

type Result<T> = core::result::Result<T, Box<dyn std::error::Error>>;

fn repl(mut vm: VM) {
    let mut input = String::new();

    loop {
        print!("> ");
        std::io::stdout().flush();
        input.clear();
        if let Ok(s) = std::io::stdin().read_line(&mut input)
            && !input.trim().is_empty()
        {
            vm.interpret(input.clone());
        }
    }
}

fn run_file(mut vm: VM, path: PathBuf) {
    let content =
        std::fs::read_to_string(&path).expect(&format!("Couln't read file '{}'", path.display()));

    vm.interpret(content);
}

fn compile(source: String) {}

fn main() {
    let mut args = std::env::args();
    let argc = args.len();

    let mut vm = VM::new(Chunk::default(), true);

    if argc == 1 {
        repl(vm);
    } else if argc == 2 {
        run_file(vm, PathBuf::from(args.nth(1).unwrap()));
    } else {
        println!("Usage: rlox [path]");
    }
}
