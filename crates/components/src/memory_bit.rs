use simulation_computer_circuit::{NANDGate, Potential, Wire};

use crate::Component;

/// One memory bit built from the four-NAND latch described in the book.
///
/// While `set` is high, the output follows `data`. When `set` goes low, the
/// cross-coupled NAND gates retain the last output value.
#[derive(Debug, Clone)]
pub struct MemoryBit {
    input: [Wire; 2],
    a: Wire,
    b: Wire,
    c: Wire,
    output: Wire,
    gates: [NANDGate; 4],
}

impl MemoryBit {
    pub fn new() -> Self {
        // The stable internal state for an output of 0 is a=1, b=1, c=1.
        Self {
            input: [Wire::default(); 2],
            a: Wire::new(true),
            b: Wire::new(true),
            c: Wire::new(true),
            output: Wire::default(),
            gates: std::array::from_fn(|_| NANDGate::default()),
        }
    }

    fn settle(&mut self) {
        let data = self.input[0].output();
        let set = self.input[1].output();

        // A feedback circuit needs a few propagation passes in a discrete
        // simulator before all four NAND outputs reach a stable state.
        for _ in 0..8 {
            self.gates[0].input(&data, &set);
            let a = self.gates[0].output();

            self.gates[1].input(&a, &set);
            let b = self.gates[1].output();

            self.gates[2].input(&a, &self.c.output());
            let output = self.gates[2].output();

            self.gates[3].input(&b, &output);
            let c = self.gates[3].output();

            let stable = a == self.a.output()
                && b == self.b.output()
                && output == self.output.output()
                && c == self.c.output();

            self.a.input(&a);
            self.b.input(&b);
            self.output.input(&output);
            self.c.input(&c);

            if stable {
                break;
            }
        }
    }
}

impl Default for MemoryBit {
    fn default() -> Self {
        Self::new()
    }
}

impl Component for MemoryBit {
    fn get_pin_count(&self) -> (usize, usize) {
        (2, 1)
    }

    fn set_pin_input(&mut self, position: usize, value: &Potential) {
        assert!(position < 2, "position must be less than 2");
        self.input[position].input(value);
    }

    fn get_pin_output(&self, position: usize) -> Potential {
        assert_eq!(position, 0, "position must be 0");
        self.output.output()
    }

    fn update_state(&mut self) {
        self.settle();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_data_while_set_and_holds_after_set_is_lowered() {
        let mut bit = MemoryBit::new();

        bit.input(&vec![false, true]);
        assert!(!bit.output()[0]);

        bit.input(&vec![true, true]);
        assert!(bit.output()[0]);

        bit.input(&vec![false, false]);
        assert!(bit.output()[0]);

        bit.input(&vec![false, true]);
        assert!(!bit.output()[0]);
    }
}
