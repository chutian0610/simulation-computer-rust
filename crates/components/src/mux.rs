use simulation_computer_circuit::{ANDGate, NOTGate, Potential, Wire};
use crate::Component;

/// A multiplexer that selects one of two bus inputs.
///
/// ```ascii
///         a[0..n]  b[0..n]
///           │        │
///        ┌──┴────────┴──┐
///  sel───┤    MuxN      ├─── out[0..n]
///        └──────────────┘
/// ```
///
/// # input
/// the first n bits are input a, the next n bits are input b,
/// and the last bit is the select signal.
///
/// # output
/// if select is low, the output is input a.
/// if select is high, the output is input b.
#[derive(Debug, Clone)]
pub struct MuxN {
    n_way: usize,
    input: Vec<Wire>,
    not_gate: NOTGate,
    and_gates_a: Vec<ANDGate>,
    and_gates_b: Vec<ANDGate>,
    or_gates: Vec<simulation_computer_circuit::ORGate>,
    output: Vec<Wire>,
}

impl MuxN {
    pub fn new(n_way: usize) -> Self {
        assert!(n_way >= 1, "n_way must be at least 1");
        Self {
            n_way,
            input: vec![Wire::default(); n_way * 2 + 1],
            not_gate: NOTGate::default(),
            and_gates_a: vec![ANDGate::default(); n_way],
            and_gates_b: vec![ANDGate::default(); n_way],
            or_gates: vec![simulation_computer_circuit::ORGate::default(); n_way],
            output: vec![Wire::default(); n_way],
        }
    }
}

impl Component for MuxN {
    fn get_pin_count(&self) -> (usize, usize) {
        (self.n_way * 2 + 1, self.n_way)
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
        self.not_gate.input(&self.input[self.n_way * 2].output());
        for i in 0..self.n_way {
            let a = self.input[i].output();
            let b = self.input[self.n_way + i].output();
            let select = self.input[self.n_way * 2].output();
            let not_select = self.not_gate.output();

            self.and_gates_a[i].input(&a, &not_select);
            self.and_gates_b[i].input(&b, &select);
            self.or_gates[i].input(&self.and_gates_a[i].output(), &self.and_gates_b[i].output());
            self.output[i].input(&self.or_gates[i].output());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mux_default() {
        let mux = MuxN::new(4);
        assert_eq!(mux.output(), vec![false, false, false, false]);
    }

    #[test]
    fn test_mux_select_a() {
        let mut mux = MuxN::new(4);
        mux.input(&vec![true, false, true, false, false, true, true, false, false]);
        assert_eq!(mux.output(), vec![true, false, true, false]);
    }

    #[test]
    fn test_mux_select_b() {
        let mut mux = MuxN::new(4);
        mux.input(&vec![true, false, true, false, false, true, true, false, true]);
        assert_eq!(mux.output(), vec![false, true, true, false]);
    }

    #[test]
    fn test_mux_one_bit() {
        let mut mux = MuxN::new(1);
        mux.input(&vec![true, false, false]);
        assert_eq!(mux.output(), vec![true]);
        mux.input(&vec![true, false, true]);
        assert_eq!(mux.output(), vec![false]);
    }

    #[test]
    #[should_panic(expected = "n_way must be at least 1")]
    fn test_mux_zero_bit_is_rejected() {
        let _ = MuxN::new(0);
    }
}
