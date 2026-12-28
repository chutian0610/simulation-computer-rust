use crate::Component;
use simulation_computer_circuit::{ANDGate, Potential, Wire};

/// Bus 1 places the number 1 on the bus when enabled.
///
/// ```ascii
///            ┌───────────┐
///  bus1──────┤   Bus 1   ├─── out[0..n]
///            └───────────┘
/// ```
///
/// # input
/// bit 0 is the enable control bit.
///
/// # output
/// if enable is high, the output is 0000...0001 (binary 1).
/// if enable is low, the output is all zeros.
#[derive(Debug, Clone)]
pub struct Bus1 {
    n_bits: usize,
    input: [Wire; 1],
    and_gates: Vec<ANDGate>,
    output: Vec<Wire>,
}

impl Bus1 {
    pub fn new(n_bits: usize) -> Self {
        assert!(n_bits >= 1, "n_bits must be at least 1");
        Self {
            n_bits,
            input: [Wire::default(); 1],
            and_gates: vec![ANDGate::default(); n_bits],
            output: vec![Wire::default(); n_bits],
        }
    }
}

impl Component for Bus1 {
    fn get_pin_count(&self) -> (usize, usize) {
        (1, self.n_bits)
    }

    fn set_pin_input(&mut self, position: usize, value: &Potential) {
        assert!(
            position < self.get_pin_count().0,
            "position must be less than {}",
            self.get_pin_count().0
        );
        self.input[position].input(value);
    }

    fn get_pin_output(&self, position: usize) -> Potential {
        assert!(
            position < self.get_pin_count().1,
            "position must be less than {}",
            self.get_pin_count().1
        );
        self.output[position].output()
    }

    fn update_state(&mut self) {
        let enable = self.input[0].output();
        for i in 0..self.n_bits {
            // Pin 0 is the least-significant bit throughout the circuit model.
            let bit_value = i == 0;
            self.and_gates[i].input(&bit_value, &enable);
            self.output[i].input(&self.and_gates[i].output());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bus1_default() {
        let bus1 = Bus1::new(8);
        assert_eq!(bus1.output(), vec![false; 8]);
    }

    #[test]
    fn test_bus1_enabled() {
        let mut bus1 = Bus1::new(8);
        bus1.input(&vec![true]);
        assert_eq!(
            bus1.output(),
            vec![true, false, false, false, false, false, false, false]
        );
    }

    #[test]
    fn test_bus1_disabled() {
        let mut bus1 = Bus1::new(8);
        bus1.input(&vec![false]);
        assert_eq!(bus1.output(), vec![false; 8]);
    }

    #[test]
    fn test_bus1_one_bit() {
        let mut bus1 = Bus1::new(1);
        bus1.input(&vec![true]);
        assert_eq!(bus1.output(), vec![true]);
    }

    #[test]
    #[should_panic(expected = "n_bits must be at least 1")]
    fn test_bus1_zero_bit_is_rejected() {
        let _ = Bus1::new(0);
    }
}
