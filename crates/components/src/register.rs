use crate::memory_bit::MemoryBit;
use crate::Component;
use simulation_computer_circuit::{ANDGate, Potential, Wire};

/// An n-bit register with set and enable control bits.
///
/// ```ascii
///           data[0..n]
///              │
///        ┌─────┴─────┐
///  set───┤  Register  ├─── data[0..n]
/// enable─┤            │
///        └────────────┘
/// ```
///
/// # input
/// the first n bits are the data input,
/// bit n is the set control bit (while high, the memory bits follow data;
/// when low, they retain the last value),
/// bit n+1 is the enable control bit.
///
/// # output
/// if enable is high, the output is the stored data.
/// if enable is low, the output is all zeros.
#[derive(Debug, Clone)]
pub struct RegisterN {
    n_bits: usize,
    input: Vec<Wire>,
    memory_bits: Vec<MemoryBit>,
    and_gates: Vec<ANDGate>,
    output: Vec<Wire>,
}

impl RegisterN {
    pub fn new(n_bits: usize) -> Self {
        assert!(n_bits >= 1, "n_bits must be at least 1");
        Self {
            n_bits,
            input: vec![Wire::default(); n_bits + 2],
            memory_bits: vec![MemoryBit::new(); n_bits],
            and_gates: vec![ANDGate::default(); n_bits],
            output: vec![Wire::default(); n_bits],
        }
    }
}

impl Component for RegisterN {
    fn get_pin_count(&self) -> (usize, usize) {
        (self.n_bits + 2, self.n_bits)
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
        let set = self.input[self.n_bits].output();
        let enable = self.input[self.n_bits + 1].output();

        for i in 0..self.n_bits {
            let data = self.input[i].output();
            self.memory_bits[i].set_pin_input(0, &data);
            self.memory_bits[i].set_pin_input(1, &set);
            self.memory_bits[i].update_state();

            self.and_gates[i].input(&self.memory_bits[i].get_pin_output(0), &enable);
            self.output[i].input(&self.and_gates[i].output());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_register_default() {
        let register = RegisterN::new(8);
        assert_eq!(register.output(), vec![false; 8]);
    }

    #[test]
    fn test_register_set_and_enable() {
        let mut register = RegisterN::new(8);
        let data = vec![true, false, true, false, true, false, true, false];
        let mut input = data.clone();
        input.push(true); // set
        input.push(true); // enable
        register.input(&input);
        register.update_state();

        // set goes low, data is captured
        register.set_pin_input(8, &false);
        register.update_state();
        register.set_pin_input(9, &true); // enable
        register.update_state();
        assert_eq!(register.output(), data);
    }

    #[test]
    fn test_register_set_without_enable() {
        let mut register = RegisterN::new(8);
        let data = vec![true, false, true, false, true, false, true, false];
        let mut input = data.clone();
        input.push(true); // set
        input.push(false); // no enable
        register.input(&input);
        register.update_state();

        register.set_pin_input(8, &false); // set goes low
        register.update_state();
        // output is all zeros because enable is off
        assert_eq!(register.output(), vec![false; 8]);
    }

    #[test]
    fn test_register_tracks_data_while_set_and_holds_afterwards() {
        let mut register = RegisterN::new(1);

        register.input(&vec![false, true, true]);
        assert_eq!(register.output(), vec![false]);

        register.input(&vec![true, true, true]);
        assert_eq!(register.output(), vec![true]);

        register.input(&vec![false, false, true]);
        assert_eq!(register.output(), vec![true]);

        register.input(&vec![false, false, true]);
        assert_eq!(register.output(), vec![true]);
    }

    #[test]
    fn test_register_enable_without_set() {
        let mut register = RegisterN::new(8);
        register.set_pin_input(9, &true); // enable
        register.update_state();
        // no data has been set yet, output is all zeros
        assert_eq!(register.output(), vec![false; 8]);
    }

    #[test]
    fn test_register_one_bit() {
        let mut register = RegisterN::new(1);
        register.input(&vec![true, true, true]);
        register.set_pin_input(1, &false);
        register.update_state();
        assert_eq!(register.output(), vec![true]);
    }

    #[test]
    #[should_panic(expected = "n_bits must be at least 1")]
    fn test_register_zero_bit_is_rejected() {
        let _ = RegisterN::new(0);
    }
}
