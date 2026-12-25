use crate::processor::{ident, number, Expression, Instruction, JumpCondition, Operation, Value};

pub fn parse_from_str(asm: &str) -> Result<Vec<Instruction>, ParseError> {
    let mut decoder = Decoder::from_code(asm);
    let result: Result<_, _> = std::iter::from_fn(|| decoder.next_instruction().transpose()).collect();
    result
}

struct Decoder<'s> {
    tokens: TokenStream<'s>,
}

impl<'s> Decoder<'s> {
    fn from_code(code: &'s str) -> Self {
        Self {
            tokens: TokenStream::new(code),
        }
    }

    fn next_instruction(&mut self) -> Result<Option<Instruction>, ParseError> {
        let Some(initial) = find_non_empty_line(&mut self.tokens)? else {
            return Ok(None);
        };

        let initial = match initial {
            RawToken::Bare(t) => t,
            RawToken::Quoted(_) => return Ok(Some(Instruction::Noop)),
        };

        let mut line = LineConsumer::new(&mut self.tokens);
        let instruction = match initial {
            "read" => Instruction::Read { result: line.expression(ident("result"))?, building: line.expression(ident("cell1"))?, position: line.expression(number(0.))? },
            "write" => Instruction::Write { value: line.expression(ident("result"))?, building: line.expression(ident("cell1"))?, position: line.expression(number(0.))? },
            "draw" => todo!("parse draw"), // clear 0 0 0 0 0 0
            "print" => todo!("parse print"), // "frog"
            "printchar" => todo!("parse printchar"), // 65
            "format" => todo!("parse format"), // "frog"
            "drawflush" => todo!("parse drawflush"), // display1
            "printflush" => todo!("parse printflush"), // message1
            "getlink" => todo!("parse getlink"), // result 0
            "control" => todo!("parse control"), // enabled block1 0 0 0 0
            "radar" => todo!("parse radar"), // enemy any any distance turret1 1 result
            "sensor" => todo!("parse sensor"), // result block1 @copper
            "set" => Instruction::Set { variable: line.expression(ident("result"))?, value: line.expression(number(0.))? },
            "op" => {
                let operation = line.next_token()?;
                let operation = match operation {
                    Some(RawToken::Bare(op)) => operation_from_name(op),
                    Some(_) => None,
                    None => Some(Operation::Add),
                };

                if let Some(operation) = operation {
                    Instruction::Operation { operation, result: line.expression(ident("result"))?, operand1: line.expression(ident("a"))?, operand2: line.expression(ident("b"))? }
                } else {
                    Instruction::Noop
                }
            },
            "select" => 'select: {
                let result = line.expression(ident("result"))?;
                let Some(condition) = line.jump_condition()? else {
                    break 'select Instruction::Noop;
                };

                Instruction::Select { result, condition, operand1: line.expression(ident("x"))?, operand2: line.expression(number(0.))?, a: line.expression(ident("a"))?, b: line.expression(ident("b"))? }
            },
            "lookup" => todo!("parse lookup"), // item result 0
            "packcolor" => todo!("parse packcolor"), // result 1 0 0 1
            "unpackcolor" => todo!("parse unpackcolor"), // r g b a color
            "wait" => todo!("parse wait"), // 0.5
            "stop" => Instruction::Stop,
            "end" => Instruction::End,
            "jump" => 'jump: {
                let target = line.next_token()?;
                let Some(condition) = line.jump_condition()? else {
                    break 'jump Instruction::Noop;
                };

                let target = match target {
                    Some(RawToken::Bare(t)) => match t.parse() {
                        Ok(t) => JumpTarget::Absolute(t),
                        _ => JumpTarget::Label(t),
                    },
                    Some(RawToken::Quoted(q)) => JumpTarget::Label(q),
                    None => JumpTarget::Absolute(-1),
                };

                let target = match target {
                    JumpTarget::Absolute(t) => t,
                    JumpTarget::Label(_) => todo!(),
                };

                Instruction::Jump { target, condition, a: line.expression(ident("x"))?, b: line.expression(number(0.))? }
            }, // -1 notEqual x false
            "setrate" => todo!("parse setrate"), // 10
            "ubind" => todo!("parse ubind"), // @poly
            "ucontrol" => todo!("parse ucontrol"), // move 0 0 0 0 0
            "uradar" => todo!("parse uradar"), // enemy any any distance 0 1 result
            "ulocate" => todo!("parse ulocate"), // building core true @copper outx outy found building
            _ => Instruction::Noop,
        };

        line.finish()?;

        Ok(Some(instruction))
    }
}

fn find_non_empty_line<'s>(tokens: &mut TokenStream<'s>) -> Result<Option<RawToken<'s>>, ParseError> {
    let initial = loop {
        let Some(initial) = tokens.get_token()? else {
            return Ok(None);
        };

        let initial = match initial {
            SourceToken::Token(t) => t,
            SourceToken::Terminator => continue,
        };

        break initial;
    };

    Ok(Some(initial))
}

struct LineConsumer<'l, 's> {
    tokens: &'l mut TokenStream<'s>,
    terminated: bool,
}

impl<'l, 's> LineConsumer<'l, 's> {
    fn new(tokens: &'l mut TokenStream<'s>) -> Self {
        Self {
            tokens,
            terminated: false,
        }
    }

    fn expression(&mut self, default: Expression) -> Result<Expression, ParseError> {
        Ok(self.try_expression()?.unwrap_or(default))
    }

    fn try_expression(&mut self) -> Result<Option<Expression>, ParseError> {
        let token = match self.next_token()? {
            Some(t) => t,
            None => return Ok(None),
        };

        let expression = match token {
            RawToken::Quoted(t) => Expression::Literal(Value::String({
                let mut chars = t[1..t.len()-1].chars();
                let mut s = String::new();
                while let Some(c) = chars.next() {
                    match c {
                        '\\' => {
                            // Escape sequence
                            let c1 = chars.next().unwrap(); // Unwrap because we've already made sure that escape sequences are complete

                            match c1 {
                                'n' => s.push('\n'),
                                'u' => todo!("unicode escape parsing"),
                                    // Canonical behavior:
                                    // Parses into unicode character if 4 digits after 'u'. Otherwise parses into the literal escape sequence.
                                '"' | '\\' => s.push(c1),
                                _ => s.extend(&['\\', c1]),
                            }
                        }
                        _ => s.push(c),
                    }
                }
                s.into()
            })),
            RawToken::Bare(t) => t.parse().ok().map(|v| Expression::Literal(Value::Number(v))).unwrap_or_else(|| match t {
                "null" => Expression::Literal(Value::Null),
                "true" => Expression::Literal(Value::Number(1.)),
                "false" => Expression::Literal(Value::Number(0.)),
                _ => Expression::Identifier(t.into()),
            })
        };

        Ok(Some(expression))
    }

    fn jump_condition(&mut self) -> Result<Option<JumpCondition>, ParseError> {
        let condition = match self.next_token()? {
            Some(RawToken::Bare(t)) => jump_condition_from_name(t),
            Some(_) => None,
            None => Some(JumpCondition::NotEqual),
        };

        Ok(condition)
    }

    fn next_token(&mut self) -> Result<Option<RawToken<'s>>, ParseError> {
        if self.terminated {
            return Ok(None);
        }

        let Some(token) = self.tokens.get_token()? else {
            self.terminated = true;
            return Ok(None);
        };

        let token = match token {
            SourceToken::Token(t) => t,
            SourceToken::Terminator => {
                self.terminated = true;
                return Ok(None);
            },
        };

        Ok(Some(token))
    }

    fn finish(mut self) -> Result<(), ParseError> {
        while let Some(_) = self.next_token()? {}
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq)]
enum JumpTarget<'s> {
    Absolute(i32),
    Label(&'s str)
}

#[derive(Clone, Debug, PartialEq)]
enum SourceToken<'s> {
    /// A non-terminator token.
    Token(RawToken<'s>),
    /// An instruction terminator. A newline or a semicolon.
    Terminator,
}

#[derive(Clone, Debug, PartialEq)]
enum RawToken<'s> {
    /// A token surrounded by double quotes `"`, including the quotes.
    Quoted(&'s str),
    /// A complete bare token, separated by whitespace.
    Bare(&'s str),
}

impl std::fmt::Display for RawToken<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "\"{self}\"")
    }
}

struct TokenStream<'s> {
    code: &'s str,
}

impl<'s> TokenStream<'s> {
    fn new(code: &'s str) -> Self {
        Self {
            code,
        }
    }

    fn get_token(&mut self) -> Result<Option<SourceToken<'s>>, ParseError> {
        // Trim non-newline whitespace
        let mut nw = self.code.len();
        for (i, c) in self.code.char_indices() {
            if c == '\n' || !c.is_whitespace() {
                nw = i;
                break;
            }
        }

        self.code = &self.code[nw..];

        // Split next token
        let mut chars = self.code.char_indices();
        let Some((_, c)) = chars.next() else {
            return Ok(None);
        };

        let token = match c {
            '\n' | ';' => {
                self.code = &self.code[1..];
                SourceToken::Terminator
            },
            '"' => {
                loop {
                    let Some((i, c)) = chars.next() else {
                        return Err(ParseError::MissingQuoteEof);
                    };

                    if c == '"' {
                        let token = &self.code[..i+1];
                        self.code = &self.code[i+1..];
                        break SourceToken::Token(RawToken::Quoted(token));
                    } else if c == '\\' {
                        chars.next();
                    } else if c == '\n' {
                        return Err(ParseError::MissingQuoteEol);
                    }
                }
            },
            _ => {
                let mut token = &self.code[..];
                while let Some((i, c)) = chars.next() {
                    if c == '"' {
                        return Err(ParseError::MissingSpace);
                    }

                    if c == ';' || c.is_whitespace() {
                        token = &self.code[..i];
                        self.code = &self.code[i..];
                        break;
                    }
                }

                SourceToken::Token(RawToken::Bare(token))
            },
        };

        Ok(Some(token))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParseError {
    MissingQuoteEof,
    MissingQuoteEol,
    MissingSpace,
    UndefinedLabel,
}

fn operation_from_name(name: &str) -> Option<Operation> {
    use Operation as O;
    let operation = match name {
        "add" => O::Add,
        "sub" => O::Sub,
        "mul" => O::Mul,
        "div" => O::Div,
        "idiv" => O::IDiv,
        "mod" => O::Mod,
        "emod" => O::EMod,
        "pow" => O::Pow,
        "equal" => O::Equal,
        "notEqual" => O::NotEqual,
        "land" => O::Land,
        "lessThan" => O::LessThan,
        "lessThanEq" => O::LessThanEq,
        "greaterThan" => O::GreaterThan,
        "greaterThanEq" => O::GreaterThanEq,
        "strictEqual" => O::StrictEqual,
        "shl" => O::Shl,
        "shr" => O::Shr,
        "ushr" => O::Ushr,
        "or" => O::Or,
        "and" => O::And,
        "xor" => O::Xor,
        "not" => O::Not,
        "max" => O::Max,
        "min" => O::Min,
        "angle" => O::Angle,
        "angleDiff" => O::AngleDiff,
        "len" => O::Len,
        "noise" => O::Noise,
        "abs" => O::Abs,
        "sign" => O::Sign,
        "log" => O::Log,
        "logN" => O::LogN,
        "log10" => O::Log10,
        "floor" => O::Floor,
        "ceil" => O::Ceil,
        "round" => O::Round,
        "sqrt" => O::Sqrt,
        "rand" => O::Rand,
        "sin" => O::Sin,
        "cos" => O::Cos,
        "tan" => O::Tan,
        "asin" => O::Asin,
        "acos" => O::Acos,
        "atan" => O::Atan,
        _ => return None,
    };

    Some(operation)
}

fn jump_condition_from_name(name: &str) -> Option<JumpCondition> {
    use JumpCondition as J;
    let condition = match name {
        "equal" => J::Equal,
        "notEqual" => J::NotEqual,
        "lessThan" => J::LessThan,
        "lessThanEq" => J::LessThanEq,
        "greaterThan" => J::GreaterThan,
        "greaterThanEq" => J::GreaterThanEq,
        "strictEqual" => J::StrictEqual,
        "always" => J::Always,
        _ => return None,
    };

    Some(condition)
}

#[cfg(test)]
mod tests {
    use crate::processor::{ident, number, string};

    use super::*;

    #[test]
    fn token_stream() {
        let mut tokens = TokenStream::new("a;b\n\"c\"");
        let t = tokens.get_token().expect("failed to parse");
        assert_eq!(";b\n\"c\"", tokens.code);

        assert_eq!(Some(SourceToken::Token(RawToken::Bare("a"))), t);
        assert_eq!(Some(SourceToken::Terminator), tokens.get_token().expect("failed to parse"));
        assert_eq!(Some(SourceToken::Token(RawToken::Bare("b"))), tokens.get_token().expect("failed to parse"));
        assert_eq!(Some(SourceToken::Terminator), tokens.get_token().expect("failed to parse"));
        assert_eq!(Some(SourceToken::Token(RawToken::Quoted("\"c\""))), tokens.get_token().expect("failed to parse"));
        assert_eq!(None, tokens.get_token().expect("failed to parse"));
    }

    #[test]
    fn parse_expression() {
        assert_eq!(Some(number(1.5)), LineConsumer::new(&mut TokenStream::new("1.5")).try_expression().expect("failed to parse"));
        assert_eq!(Some(Expression::Literal(Value::Null)), LineConsumer::new(&mut TokenStream::new("null")).try_expression().expect("failed to parse"));
        assert_eq!(Some(number(1.)), LineConsumer::new(&mut TokenStream::new("true")).try_expression().expect("failed to parse"));
        assert_eq!(Some(number(0.)), LineConsumer::new(&mut TokenStream::new("false")).try_expression().expect("failed to parse"));
        assert_eq!(Some(string("abc")), LineConsumer::new(&mut TokenStream::new("\"abc\"")).try_expression().expect("failed to parse"));

        assert_eq!(Some(ident("identifier")), LineConsumer::new(&mut TokenStream::new("identifier")).try_expression().expect("failed to parse"));
        assert_eq!(Some(ident("1.0a+'")), LineConsumer::new(&mut TokenStream::new("1.0a+'")).try_expression().expect("failed to parse"));

        assert_eq!(Err(ParseError::MissingQuoteEof), LineConsumer::new(&mut TokenStream::new("\"")).try_expression());
    }

    #[test]
    fn non_empty_line() {
        assert_eq!(Some(RawToken::Bare("a")), find_non_empty_line(&mut TokenStream::new(";\n;a;\n")).expect("failed to parse"));
    }
}
