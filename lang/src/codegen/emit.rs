use std::fmt::{self, Write};

use sim::processor::{Expression, Instruction, JumpCondition, LookupTable, Operation, Value};

use crate::codegen::asm::{AsmLine, Block, Program};

pub struct Emitter<W: Write> {
    output: W,
}

impl<W: Write> Emitter<W> {
    pub fn new(output: W) -> Self {
        Self { output }
    }

    pub fn emit_program(&mut self, program: &Program) -> fmt::Result {
        self.emit_block(&program.main)?;
        for f in &program.functions {
            writeln!(self.output, "{}:", f.label)?;
            self.emit_block(&f.body)?;
        }

        Ok(())
    }

    fn emit_block(&mut self, block: &Block) -> fmt::Result {
        for l in &block.lines {
            match l {
                AsmLine::Instruction(instruction) => writeln!(self.output, "{}", Emit(instruction))?,
                AsmLine::Label(label) => writeln!(self.output, "{}:", label)?,
            }
        }

        Ok(())
    }
}

struct Emit<'a, T>(&'a T);

impl fmt::Display for Emit<'_, Instruction> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use Instruction as I;
        #[allow(unused_variables)] // TODO: remove after fully implemented
        match self.0 {
            I::Noop => write!(f, "noop"),
            I::Wait { time } => write!(f, "wait {}", Emit(time)),
            I::Stop => write!(f, "stop"),
            I::End => write!(f, "end"),
            I::Jump { target, condition, a, b } => write!(f, "jump {} {} {} {}", target, Emit(condition), Emit(a), Emit(b)),
            I::Set { variable, value } => write!(f, "set {} {}", Emit(variable), Emit(value)),
            I::Operation { result, operation, operand1, operand2 } => write!(f, "op {} {} {} {}", Emit(operation), Emit(result), Emit(operand1), Emit(operand2)),
            I::Select { result, condition, operand1, operand2, a, b } => write!(f, "select {} {} {} {} {} {}", Emit(result), Emit(condition), Emit(operand1), Emit(operand2), Emit(a), Emit(b)),
            I::Lookup { result, table, index } => write!(f, "lookup {} {} {}", Emit(table), Emit(result), Emit(index)),
            I::PackColor { result, r, g, b, a } => write!(f, "packcolor {} {} {} {}", Emit(r), Emit(g), Emit(b), Emit(a)),
            I::Sensor { result, building, property } => write!(f, "sensor {} {} {}", Emit(result), Emit(building), Emit(property)),
            I::Control { property, building, value } => todo!("todo emit control after upstream is finished"),
            I::Radar { building, target_types, sort, order, result } => todo!("todo emit radar after upstream is finished"),
            I::PrintFlush { building } => write!(f, "printflush {}", Emit(building)),
            I::DrawFlush { building } => write!(f, "drawflush {}", Emit(building)),
            I::GetLink { result, index } => write!(f, "getlink {} {}", Emit(result), Emit(index)),
            I::UnitBind { target } => write!(f, "ubind {}", Emit(target)),
            I::UnitControl { command, argument1, argument2, argument3 } => todo!("todo emit ucontrol after upstream is finished"),
            I::UnitRadar { target_types, order, sort, result } => todo!("todo emit uradar after upstream is finished"),
            I::UnitLocate { block_type, building_type, is_enemy, result_x, result_y, result_found, result_building } => todo!("todo emit ulocate after upstream is finished"),
            I::Read { result, building, position } => write!(f, "read {} {} {}", Emit(result), Emit(building), Emit(position)),
            I::Write { building, position, value } => write!(f, "write {} {} {}", Emit(value), Emit(building), Emit(position)),
            I::Draw {  } => todo!("todo emit draw after upstream is finished"),
            I::Print { message } => write!(f, "print {}", Emit(message)),
        }
    }
}

impl fmt::Display for Emit<'_, Expression> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            Expression::Builtin(_) => todo!(),
            Expression::Literal(value) => write!(f, "{}", Emit(value)),
            Expression::Identifier(ident) => write!(f, "{ident}"),
        }
    }
}

impl fmt::Display for Emit<'_, Value> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0  {
            Value::Null => write!(f, "null"),
            Value::Number(n) => write!(f, "{n}"),
            Value::String(s) => write!(f, "{s:?}"),
        }
    }
}

impl fmt::Display for Emit<'_, JumpCondition> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0  {
            JumpCondition::Equal => write!(f, "equal"),
            JumpCondition::NotEqual => write!(f, "notEqual"),
            JumpCondition::LessThan => write!(f, "lessThan"),
            JumpCondition::LessThanEq => write!(f, "lessThanEq"),
            JumpCondition::GreaterThan => write!(f, "greaterThan"),
            JumpCondition::GreaterThanEq => write!(f, "greaterThanEq"),
            JumpCondition::StrictEqual => write!(f, "strictEqual"),
            JumpCondition::Always => write!(f, "always"),
        }
    }
}

impl fmt::Display for Emit<'_, Operation> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            Operation::Add => write!(f, "add"),
            Operation::Sub => write!(f, "sub"),
            Operation::Mul => write!(f, "mul"),
            Operation::Div => write!(f, "div"),
            Operation::IDiv => write!(f, "idiv"),
            Operation::Mod => write!(f, "mod"),
            Operation::EMod => write!(f, "emod"),
            Operation::Pow => write!(f, "pow"),
            Operation::Equal => write!(f, "equal"),
            Operation::NotEqual => write!(f, "notEqual"),
            Operation::Land => write!(f, "land"),
            Operation::LessThan => write!(f, "lessThan"),
            Operation::LessThanEq => write!(f, "lessThanEq"),
            Operation::GreaterThan => write!(f, "greaterThan"),
            Operation::GreaterThanEq => write!(f, "greaterThanEq"),
            Operation::StrictEqual => write!(f, "strictEqual"),
            Operation::Shl => write!(f, "shl"),
            Operation::Shr => write!(f, "shr"),
            Operation::Ushr => write!(f, "ushr"),
            Operation::Or => write!(f, "or"),
            Operation::And => write!(f, "and"),
            Operation::Xor => write!(f, "xor"),
            Operation::Not => write!(f, "not"),
            Operation::Max => write!(f, "max"),
            Operation::Min => write!(f, "min"),
            Operation::Angle => write!(f, "angle"),
            Operation::AngleDiff => write!(f, "angleDiff"),
            Operation::Len => write!(f, "len"),
            Operation::Noise => write!(f, "noise"),
            Operation::Abs => write!(f, "abs"),
            Operation::Sign => write!(f, "sign"),
            Operation::Log => write!(f, "log"),
            Operation::LogN => write!(f, "logn"),
            Operation::Log10 => write!(f, "log10"),
            Operation::Floor => write!(f, "floor"),
            Operation::Ceil => write!(f, "ceil"),
            Operation::Round => write!(f, "round"),
            Operation::Sqrt => write!(f, "sqrt"),
            Operation::Rand => write!(f, "rand"),
            Operation::Sin => write!(f, "sin"),
            Operation::Cos => write!(f, "cos"),
            Operation::Tan => write!(f, "tan"),
            Operation::Asin => write!(f, "asin"),
            Operation::Acos => write!(f, "acos"),
            Operation::Atan => write!(f, "atan"),
        }
    }
}

impl fmt::Display for Emit<'_, LookupTable> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0  {
            LookupTable::Unit => write!(f, "unit"),
            LookupTable::Item => write!(f, "item"),
            LookupTable::Liquid => write!(f, "liquid"),
            LookupTable::Building => write!(f, "building"),
        }
    }
}

impl<'a, T, const N: usize> fmt::Display for Emit<'a, [T; N]>
where
    Emit<'a, T>: fmt::Display,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if N == 0 {
            return Ok(());
        }

        write!(f, "{}", Emit(&self.0[0]))?;

        for i in 1..N {
            write!(f, " {}", Emit(&self.0[i]))?;
        }

        Ok(())
    }
}
