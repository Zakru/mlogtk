use super::EnvironmentTarget;

pub struct NamedLogger {
    name: String,
}

impl NamedLogger {
    pub fn new(name: String) -> Self {
        Self {
            name,
        }
    }
}

impl EnvironmentTarget for NamedLogger {
    fn print(&mut self, message: &str) {
        println!("{}: {}", self.name, message);
    }
}
