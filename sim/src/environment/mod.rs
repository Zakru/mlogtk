use std::collections::HashMap;

use message::NamedLogger;

pub mod message;
pub mod memory;

pub struct Environment<'e> {
    buildings: HashMap<String, Box<dyn EnvironmentTarget + 'e>>,
}

impl<'e> Environment<'e> {
    pub fn new() -> Self {
        Self {
            buildings: Default::default(),
        }
    }

    pub fn get_building(&mut self, name: &str) -> Option<&mut (dyn EnvironmentTarget + 'e)> {
        self.buildings.get_mut(name).map(move |b| &mut **b)
    }

    pub fn add_logger(&mut self) -> Result<String, ()> {
        for i in 1..=9 {
            let name = format!("message{i}");
            if self.buildings.contains_key(&name) {
                continue;
            }

            self.buildings.insert(name.clone(), Box::new(NamedLogger::new(name.clone())));
            return Ok(name);
        }

        Err(())
    }

    pub fn insert_building(&mut self, name: String, building: Box<dyn EnvironmentTarget + 'e>) {
        self.buildings.insert(name, building);
    }
}

pub trait EnvironmentTarget {
    fn print(&mut self, _message: &str) {/* no-op */}
    fn read(&self, _position: u64) -> Option<f64> { None }
    fn write(&mut self, _position: u64, _value: f64) {/* no-op */}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_building() {
        struct Test;
        impl EnvironmentTarget for Test {}

        let mut env = Environment::new();

        let building = Box::new(Test);
        let expected = &raw const *building.as_ref();
        env.insert_building("test1".into(), building);

        assert!(matches!(env.get_building("test1").map(|b| &raw const *b), Some(addr) if std::ptr::addr_eq(addr, expected)));
    }
}
