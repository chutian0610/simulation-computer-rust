use simulation_computer_circuit::{ANDGate, NOTGate, ORGate, Potential, Wire};
use crate::{Component, big_gates::ORGate3};

use crate::big_gates::ORGateN;

fn encoder_output_bits(n_inputs: usize) -> usize {
    assert!(n_inputs >= 1, "n_inputs must be at least 1");
    if n_inputs == 1 {
        1
    } else {
        (usize::BITS - (n_inputs - 1).leading_zeros()) as usize
    }
}

/// Generic one-hot encoder.
///
/// The input must contain at most one high bit. The output is the little-
/// endian binary index of that input. For one input, the single output bit is
/// always zero because the only valid index is zero.
#[derive(Debug, Clone)]
pub struct EncoderN {
    n_inputs: usize,
    n_outputs: usize,
    input: Vec<Wire>,
    or_gates: Vec<ORGateN>,
    output: Vec<Wire>,
}

impl EncoderN {
    pub fn new(n_inputs: usize) -> Self {
        let n_outputs = encoder_output_bits(n_inputs);
        Self {
            n_inputs,
            n_outputs,
            input: vec![Wire::default(); n_inputs],
            or_gates: (0..n_outputs)
                .map(|_| ORGateN::new(n_inputs))
                .collect(),
            output: vec![Wire::default(); n_outputs],
        }
    }
}

impl Component for EncoderN {
    fn get_pin_output(&self, position: usize) -> Potential {
        assert!(
            position < self.get_pin_count().1,
            "position must be less than {}",
            self.get_pin_count().1
        );
        self.output[position].output()
    }

    fn set_pin_input(&mut self, position: usize, value: &Potential) {
        assert!(
            position < self.get_pin_count().0,
            "position must be less than {}",
            self.get_pin_count().0
        );
        self.input[position].input(value);
    }

    fn update_state(&mut self) {
        let high_inputs = self
            .input
            .iter()
            .filter(|wire| wire.output())
            .count();
        assert!(
            high_inputs <= 1,
            "EncoderN input must be one-hot"
        );

        for output_bit in 0..self.n_outputs {
            let mut terms = Vec::with_capacity(self.n_inputs);
            for input_index in 0..self.n_inputs {
                let selected = (input_index & (1usize << output_bit)) != 0;
                terms.push(self.input[input_index].output() && selected);
            }
            self.or_gates[output_bit].input(&terms);
            self.output[output_bit].input(&self.or_gates[output_bit].output()[0]);
        }
    }

    fn get_pin_count(&self) -> (usize, usize) {
        (self.n_inputs, self.n_outputs)
    }
}

/// Generic priority encoder.
///
/// When multiple inputs are high, the highest input index wins. The last
/// output pin is `valid`, which is high whenever any input is high.
#[derive(Debug, Clone)]
pub struct PriorityEncoderN {
    n_inputs: usize,
    n_outputs: usize,
    input: Vec<Wire>,
    higher_or_gates: Vec<ORGateN>,
    not_higher_gates: Vec<NOTGate>,
    candidate_gates: Vec<ANDGate>,
    output_or_gates: Vec<ORGateN>,
    valid_or_gate: ORGateN,
    output: Vec<Wire>,
}

impl PriorityEncoderN {
    pub fn new(n_inputs: usize) -> Self {
        let n_outputs = encoder_output_bits(n_inputs);
        Self {
            n_inputs,
            n_outputs,
            input: vec![Wire::default(); n_inputs],
            higher_or_gates: (0..n_inputs)
                .map(|_| ORGateN::new(n_inputs))
                .collect(),
            not_higher_gates: vec![NOTGate::default(); n_inputs],
            candidate_gates: vec![ANDGate::default(); n_inputs],
            output_or_gates: (0..n_outputs)
                .map(|_| ORGateN::new(n_inputs))
                .collect(),
            valid_or_gate: ORGateN::new(n_inputs),
            output: vec![Wire::default(); n_outputs + 1],
        }
    }
}

impl Component for PriorityEncoderN {
    fn get_pin_output(&self, position: usize) -> Potential {
        assert!(
            position < self.get_pin_count().1,
            "position must be less than {}",
            self.get_pin_count().1
        );
        self.output[position].output()
    }

    fn set_pin_input(&mut self, position: usize, value: &Potential) {
        assert!(
            position < self.get_pin_count().0,
            "position must be less than {}",
            self.get_pin_count().0
        );
        self.input[position].input(value);
    }

    fn update_state(&mut self) {
        let inputs: Vec<Potential> = self.input.iter().map(Wire::output).collect();
        self.valid_or_gate.input(&inputs);
        let valid = self.valid_or_gate.output()[0];

        let mut candidates = vec![false; self.n_inputs];
        for input_index in 0..self.n_inputs {
            let mut higher_inputs = vec![false; self.n_inputs];
            for higher_index in input_index + 1..self.n_inputs {
                higher_inputs[higher_index] = inputs[higher_index];
            }
            self.higher_or_gates[input_index].input(&higher_inputs);
            self.not_higher_gates[input_index]
                .input(&self.higher_or_gates[input_index].output()[0]);
            self.candidate_gates[input_index].input(
                &inputs[input_index],
                &self.not_higher_gates[input_index].output(),
            );
            candidates[input_index] = self.candidate_gates[input_index].output();
        }

        for output_bit in 0..self.n_outputs {
            let mut terms = Vec::with_capacity(self.n_inputs);
            for input_index in 0..self.n_inputs {
                let selected = (input_index & (1usize << output_bit)) != 0;
                terms.push(candidates[input_index] && selected);
            }
            self.output_or_gates[output_bit].input(&terms);
            self.output[output_bit].input(&self.output_or_gates[output_bit].output()[0]);
        }
        self.output[self.n_outputs].input(&valid);
    }

    fn get_pin_count(&self) -> (usize, usize) {
        (self.n_inputs, self.n_outputs + 1)
    }
}

/// 2-1 Simple Encoder.
///
/// # description
/// [Simple Encoder](https://en.wikipedia.org/wiki/Encoder_(digital)) convert 2 bits to 1 bit.
///
/// # truth table
/// | I0 | I1 | OUT |
/// |---|---|---|
/// | 1 | 0 | 0 |
/// | 0 | 1 | 1 |
#[derive(Debug, Default, Clone)]
pub struct Encoder2_1 {
    input: [Wire; 2],
    output: [Wire; 1],
}

impl Component for Encoder2_1 {
    fn get_pin_count(&self) -> (usize, usize) {
        (2, 1)
    }
    fn set_pin_input(&mut self, position: usize, value: &Potential) {
        assert!(
            position < self.get_pin_count().0,
            "position  must be less than {}",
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
        self.output[0].input(&self.input[1].output());
    }
}

/// 4-2 Simple Encoder.
///
/// # description
/// [Simple Encoder](https://en.wikipedia.org/wiki/Encoder_(digital)) convert 4 bits to 2 bit.
///
/// # truth table
/// | I0 | I1 | I2 | I3 | OUT0 | OUT1 |
/// |---|---|---|---|---|---|
/// | 1 | 0 | 0 | 0 | 0 | 0 |
/// | 0 | 1 | 0 | 0 | 1 | 0 |
/// | 0 | 0 | 1 | 0 | 0 | 1 |
/// | 0 | 0 | 0 | 1 | 1 | 1 |
/// # input
///
/// ```mermaid
///  ---
///  title: "input Packet"
///  ---
///  packet-beta
///  0: "I0"
///  1: "I1"
///  2: "I2"
///  3: "I3"
/// ```
///
/// # output
///
/// ```mermaid
///  ---
///  title: "out Packet"
///  ---
///  packet-beta
///  0: "out0"
///  1: "out1"
/// ```
#[derive(Debug, Default, Clone)]
pub struct Encoder4_2 {
    input: [Wire; 4],
    output: [Wire; 2],
    or_gates: [ORGate; 2],
}

impl Component for Encoder4_2 {
    fn get_pin_count(&self) -> (usize, usize) {
        (4, 2)
    }
    fn set_pin_input(&mut self, position: usize, value: &Potential) {
        assert!(
            position < self.get_pin_count().0,
            "position  must be less than {}",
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
        self.or_gates[0].input(&self.input[3].output(), &self.input[1].output());
        self.or_gates[1].input(&self.input[3].output(), &self.input[2].output());
        self.output[0].input(&self.or_gates[0].output());
        self.output[1].input(&self.or_gates[1].output());
    }
}

/// 4-2 Priority Encoder.
///
/// # description
/// 4-2 [Priority Encoder](https://en.wikipedia.org/wiki/Priority_encoder) is a 4-2 Encoder with priority.
/// The priority is I3 > I2 > I1 > I0.
///
/// # truth table
///
/// | I0 | I1 | I2 | I3 | OUT0 | OUT1 | v |
/// |---|---|---|---|---|---|---|
/// | 0 | 0 | 0 | 0 | any | any | 0 |
/// | 1 | 0 | 0 | 0 | 0 | 0 | 1 |
/// | any | 1 | 0 | 0 | 1 | 0 | 1 |
/// | any | any | 1 | 0 | 0 | 1 | 1 |
/// | any | any | any | 1 | 1 | 1 | 1 |
///
/// 1. any means input 0 or 1.
/// 2. v means wheather the input is valid.
///
/// # input
///
/// ```mermaid
///  ---
///  title: "input Packet"
///  ---
///  packet-beta
///  0: "I0"
///  1: "I1"
///  2: "I2"
///  3: "I3"
/// ```
///
/// # output
///
/// ```mermaid
///  ---
///  title: "out Packet"
///  ---
///  packet-beta
///  0: "out0"
///  1: "out1"
///  2: "v"
/// ```
///
#[derive(Debug, Default, Clone)]
pub struct PriorityEncoder4_2 {
    input: [Wire; 4],
    output: [Wire; 3],
    or_gate_1: ORGate,
    or_gate_2: ORGate,
    and_gate: ANDGate,
    not_gate: NOTGate,
    big_or: ORGate3,
}

impl Component for PriorityEncoder4_2 {
    fn get_pin_count(&self) -> (usize, usize) {
        (4, 3)
    }
    fn set_pin_input(&mut self, position: usize, value: &Potential) {
        assert!(
            position < self.get_pin_count().0,
            "position  must be less than {}",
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
        self.or_gate_1
            .input(&self.input[3].output(), &self.input[2].output());
        let o1 = &self.or_gate_1.output();
        self.output[1].input(o1);

        self.not_gate.input(&self.input[2].output());
        self.and_gate
            .input(&self.input[1].output(), &self.not_gate.output());
        self.or_gate_2
            .input(&self.input[3].output(), &self.and_gate.output());
        let o0 = &self.or_gate_2.output();
        self.output[0].input(o0);
        self.big_or.input(&vec![
            o1.to_owned(),
            self.input[0].output(),
            self.input[1].output(),
        ]);
        // v
        self.output[2].input(&self.big_or.output()[0]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[test]
    fn test_encoder_n_three_inputs() {
        let mut encoder = EncoderN::new(3);
        encoder.input(&vec![false, false, true]);
        assert_eq!(encoder.output(), vec![false, true]);
    }

    #[test]
    fn test_encoder_n_one_input() {
        let mut encoder = EncoderN::new(1);
        encoder.input(&vec![true]);
        assert_eq!(encoder.output(), vec![false]);
    }

    #[test]
    fn test_encoder_n_exhaustive_five_input_one_hot_table() {
        let mut encoder = EncoderN::new(5);
        for index in 0usize..5 {
            let mut input = vec![false; 5];
            input[index] = true;
            encoder.input(&input);

            let expected = vec![index & 1 != 0, index & 2 != 0, index & 4 != 0];
            assert_eq!(encoder.output(), expected);
        }
    }

    #[test]
    #[should_panic(expected = "n_inputs must be at least 1")]
    fn test_encoder_n_zero_inputs_is_rejected() {
        let _ = EncoderN::new(0);
    }

    #[test]
    #[should_panic(expected = "EncoderN input must be one-hot")]
    fn test_encoder_n_rejects_multiple_high_inputs() {
        let mut encoder = EncoderN::new(3);
        encoder.input(&vec![true, false, true]);
    }

    #[test]
    fn test_priority_encoder_n_prefers_highest_input() {
        let mut encoder = PriorityEncoderN::new(5);
        encoder.input(&vec![true, false, true, true, false]);
        // Input 3 wins: binary 011, valid = 1.
        assert_eq!(encoder.output(), vec![true, true, false, true]);
    }

    #[test]
    fn test_priority_encoder_n_reports_invalid_input() {
        let mut encoder = PriorityEncoderN::new(4);
        encoder.input(&vec![false, false, false, false]);
        assert_eq!(encoder.output(), vec![false, false, false]);
    }

    #[test]
    fn test_priority_encoder_n_exhaustive_single_inputs() {
        let mut encoder = PriorityEncoderN::new(5);
        for index in 0usize..5 {
            let mut input = vec![false; 5];
            input[index] = true;
            encoder.input(&input);

            let expected = vec![
                index & 1 != 0,
                index & 2 != 0,
                index & 4 != 0,
                true,
            ];
            assert_eq!(encoder.output(), expected);
        }
    }

    #[test]
    #[should_panic(expected = "n_inputs must be at least 1")]
    fn test_priority_encoder_n_zero_inputs_is_rejected() {
        let _ = PriorityEncoderN::new(0);
    }

    #[test]
    fn test_encoder2_1_default() {
        let enabler = Encoder2_1::default();
        assert_eq!(enabler.output(), vec![false]);
    }
    #[rstest]
    #[case(vec![true,false],vec![false])]
    #[case(vec![false,true],vec![true])]
    fn test_encoder2_1_truth_table(
        #[case] input: Vec<Potential>,
        #[case] expected: Vec<Potential>,
    ) {
        let mut enabler = Encoder2_1::default();
        enabler.input(&input);
        assert_eq!(enabler.output(), expected);
    }
    #[test]
    fn test_encoder4_2_default() {
        let enabler = Encoder4_2::default();
        assert_eq!(enabler.output(), vec![false, false]);
    }
    #[rstest]
    #[case(vec![true,false,false,false],vec![false,false])]
    #[case(vec![false,true,false,false],vec![true,false])]
    #[case(vec![false,false,true,false],vec![false,true])]
    #[case(vec![false,false,false,true],vec![true,true])]
    fn test_encoder4_2_truth_table(
        #[case] input: Vec<Potential>,
        #[case] expected: Vec<Potential>,
    ) {
        let mut enabler = Encoder4_2::default();
        enabler.input(&input);
        assert_eq!(enabler.output(), expected);
    }
    #[test]
    fn test_priority_encoder4_2_default() {
        let enabler = PriorityEncoder4_2::default();
        assert_eq!(enabler.output(), vec![false, false, false]);
    }
    #[rstest]
    #[case(vec![false,false,false,false],vec![false,false,false])]
    #[case(vec![true,false,false,false],vec![false,false,true])]
    #[case(vec![false,true,false,false],vec![true,false,true])]
    #[case(vec![false,false,true,false],vec![false,true,true])]
    #[case(vec![false,false,false,true],vec![true,true,true])]
    fn test_priority_encoder4_2_truth_table(
        #[case] input: Vec<Potential>,
        #[case] expected: Vec<Potential>,
    ) {
        let mut enabler = PriorityEncoder4_2::default();
        enabler.input(&input);
        assert_eq!(enabler.output(), expected);
    }
}
