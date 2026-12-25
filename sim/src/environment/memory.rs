use super::EnvironmentTarget;

impl<const N: usize> EnvironmentTarget for [f64; N] {
    fn read(&self, position: u64) -> Option<f64> {
        if (position as usize) < N {
            Some(self[position as usize])
        } else {
            None
        }
    }

    fn write(&mut self, position: u64, value: f64) {
        if (position as usize) < N {
            self[position as usize] = value
        }
    }
}
