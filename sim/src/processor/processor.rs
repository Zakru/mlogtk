use std::collections::HashMap;

use crate::{environment::{Environment, EnvironmentTarget}, processor::JumpCondition};

use super::{Expression, Instruction, Value};

pub struct Processor {
    variables: HashMap<String, Value>,
    counter: usize,
}

impl Processor {
    pub fn new() -> Self {
        Self {
            variables: Default::default(),
            counter: 0,
        }
    }

    pub fn tick(&mut self, program: &[Instruction], environment: &mut Environment) {
        let instruction = &program[self.counter];
        self.counter = (self.counter + 1) % program.len();
        use Instruction as I;
        match instruction {
            I::Read {
                result,
                building,
                position,
            } => {
                if let Some(building) = Self::get_building_in_environment(environment, building) {
                    self.assign(result, building.read(self.evaluate(position).as_int()).map_or_default(Into::into));
                }
            },
            I::Write {
                building,
                position,
                value,
            } => {
                if let Some(building) = Self::get_building_in_environment(environment, building) {
                    building.write(self.evaluate(position).as_int(), self.evaluate(value).as_number());
                }
            },
            I::Set {
                variable,
                value,
            } => {
                self.assign(variable, self.evaluate(value));
            },
            I::Operation {
                result,
                operation,
                operand1,
                operand2,
            } => {
                let (a_raw, b_raw) = (self.evaluate(operand1), self.evaluate(operand2));
                let (a, b) = (a_raw.as_number(), b_raw.as_number());

                use super::Operation as O;
                let r = match operation {
                    O::Add => a + b,
                    O::Sub => a - b,
                    O::Mul => a * b,
                    O::Div => a / b,
                    O::IDiv => a.div_euclid(b),
                    O::Mod => a % b,
                    O::EMod => a.rem_euclid(b),
                    O::Pow => a.powf(b),
                    O::Equal => (a == b) as u8 as f64,
                    O::NotEqual => (a != b) as u8 as f64,
                    O::Land => (a != 0. && b != 0.) as u8 as f64,
                    O::LessThan => (a < b) as u8 as f64,
                    O::LessThanEq => (a <= b) as u8 as f64,
                    O::GreaterThan => (a > b) as u8 as f64,
                    O::GreaterThanEq => (a >= b) as u8 as f64,
                    O::StrictEqual => (a != b) as u8 as f64,
                    O::Shl => ((a as i64) << b as i64) as f64,
                    O::Shr => (a as i64 >> b as i64) as f64,
                    O::Ushr => ((a as i64 as u64) >> b as i64) as i64 as f64,
                    O::Or => (a as i64 | b as i64) as f64,
                    O::And => (a as i64 & b as i64) as f64,
                    O::Xor => (a as i64 ^ b as i64) as f64,
                    O::Not => !(a as i64) as f64,
                    O::Max => a.max(b),
                    O::Min => a.min(b),
                    O::Angle => a.atan2(b).to_degrees(),
                    O::AngleDiff => {
                        let c = (b - a).rem_euclid(360.);
                        c.min(360. - c)
                    },
                    O::Len => (a*a + b*b).sqrt(),
                    O::Noise => unimplemented!("2D noise unimplemented"),
                    O::Abs => a.abs(),
                    O::Sign => if a == 0. { 0. } else { a.signum() },
                    O::Log => a.ln(),
                    O::LogN => a.log(b),
                    O::Log10 => a.log10(),
                    O::Floor => a.floor(),
                    O::Ceil => a.ceil(),
                    O::Round => a.round(),
                    O::Sqrt => a.sqrt(),
                    O::Rand => unimplemented!("RNG unimplemented"),
                    O::Sin => a.sin(),
                    O::Cos => a.cos(),
                    O::Tan => a.tan(),
                    O::Asin => a.asin(),
                    O::Acos => a.acos(),
                    O::Atan => a.atan(),
                };

                let result_value = match r.is_nan() {
                    true => Value::Null,
                    false => r.into(),
                };

                self.assign(result, result_value);
            },
            I::Select { result, condition, operand1, operand2, a, b } => {
                let value = if self.evaluate_condition(*condition, operand1, operand2) {
                    self.evaluate(a)
                } else {
                    self.evaluate(b)
                };

                self.assign(result, value);
            }
            I::End => {
                self.counter = 0;
            },
            I::Jump {
                target,
                condition,
                a,
                b,
            } => {
                if self.evaluate_condition(*condition, a, b) {
                    self.counter = *target as usize;
                }
            },
            i => todo!("unimplemented instruction: {i:?}")
        }
    }

    fn assign(&mut self, variable: &Expression, value: Value) {
        let Expression::Identifier(identifier) = variable else {
            return;
        };

        self.variables.insert(identifier.clone(), value);
    }

    fn evaluate(&self, expression: &Expression) -> Value {
        use Expression as E;
        match expression {
            E::Builtin(_) => todo!(),
            E::Literal(value) => value.clone(),
            E::Identifier(identifier) => self.variables.get(identifier).cloned().unwrap_or_default(),
        }
    }

    fn evaluate_condition(&self, condition: JumpCondition, a: &Expression, b: &Expression) -> bool {
        match condition {
            JumpCondition::Equal => self.evaluate(a).as_number() == self.evaluate(b).as_number(),
            JumpCondition::NotEqual => self.evaluate(a).as_number() != self.evaluate(b).as_number(),
            JumpCondition::LessThan => self.evaluate(a).as_number() < self.evaluate(b).as_number(),
            JumpCondition::LessThanEq => self.evaluate(a).as_number() <= self.evaluate(b).as_number(),
            JumpCondition::GreaterThan => self.evaluate(a).as_number() > self.evaluate(b).as_number(),
            JumpCondition::GreaterThanEq => self.evaluate(a).as_number() >= self.evaluate(b).as_number(),
            JumpCondition::StrictEqual => self.evaluate(a) == self.evaluate(b),
            JumpCondition::Always => true,
        }
    }

    fn get_building_in_environment<'b, 'e>(environment: &'b mut Environment<'e>, building: &Expression) -> Option<&'b mut (dyn EnvironmentTarget + 'e)> {
        let Expression::Identifier(identifier) = building else {
            return None;
        };

        environment.get_building(identifier)
    }
}

impl Default for Processor {
    fn default() -> Self {
        Self::new()
    }
}
