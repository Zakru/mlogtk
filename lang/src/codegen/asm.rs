//! Structured assembly to be emitted

use sim::processor::Instruction;

pub struct Program {
    pub main: Block,
    pub functions: Vec<Function>,
}

pub struct Function {
    pub label: String,
    pub body: Block,
}

pub struct Block {
    pub lines: Vec<AsmLine>,
}

pub enum AsmLine {
    Instruction(Instruction),
    Label(String),
}
