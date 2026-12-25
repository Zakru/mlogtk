mod emit;
pub mod parse;

/// # mlog assembly parsing
///
/// This module defines structures for parsing mlog assembly instructions.
/// Everything is available in a sans-I/O API.

#[cfg(test)]
mod tests {
    use super::*;
    use crate::processor::{ident, number, string, Instruction};

    #[test]
    fn test_parse_simple_asm() {
        let output = parse::parse_from_str(r#"
            set a 1.5; set
            stop
            set b "b"
        "#).expect("parse error");

        assert_eq!(vec![
            Instruction::Set { variable: ident("a"), value: number(1.5) },
            Instruction::Set { variable: ident("result"), value: number(0.) },
            Instruction::Stop,
            Instruction::Set { variable: ident("b"), value: string("b") },
        ], output);
    }
}
