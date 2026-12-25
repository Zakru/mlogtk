use std::{cmp::Ordering, rc::Rc};

#[derive(Clone, Debug, Default, PartialEq)]
pub enum Value {
    #[default]
    Null,
    Number(f64),
    String(Rc<String>),
}

impl Value {
    pub fn as_number(&self) -> f64 {
        match self {
            Value::Null => 0.,
            Value::Number(n) => *n,
            Value::String(_) => 1.,
        }
    }

    pub fn as_int(&self) -> u64 {
        self.as_number() as u64
    }
}

impl From<f64> for Value {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}

impl std::cmp::PartialOrd for Value {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        match (self, other) {
            (Value::Null, Value::Null) => Some(Ordering::Equal),
            (Value::Number(a), Value::Number(b)) => a.partial_cmp(b),
            (Value::String(a), Value::String(b)) => (a == b).then_some(Ordering::Equal),
            _ => None,
        }
    }
}
