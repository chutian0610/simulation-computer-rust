use crate::big_gates::ANDGateN;
use crate::enabler::EnablerN;
use crate::Component;
use simulation_computer_circuit::{ANDGate, NOTGate, Potential, Wire};

fn decoder_output_count(n_bits: usize) -> usize {
    assert!(n_bits >= 1, "n_bits must be at least 1");
    assert!(
        n_bits < usize::BITS as usize,
        "n_bits is too large for the platform"
    );
    1usize << n_bits
}

/// Generic N-to-2^N decoder.
///
/// Input pin 0 is the least-significant address bit. Exactly one output is
/// high after each update, at the index represented by the input bits.
#[derive(Debug, Clone)]
pub struct DecoderN {
    n_bits: usize,
    input: Vec<Wire>,
    not_gates: Vec<NOTGate>,
    and_gates: Vec<ANDGateN>,
    output: Vec<Wire>,
}

/// Explicit alias for the 4-to-16 decoder used by the book's RAM.
pub type Decoder4_16 = DecoderN;

impl DecoderN {
    pub fn new(n_bits: usize) -> Self {
        let n_outputs = decoder_output_count(n_bits);
        Self {
            n_bits,
            input: vec![Wire::default(); n_bits],
            not_gates: vec![NOTGate::default(); n_bits],
            and_gates: (0..n_outputs).map(|_| ANDGateN::new(n_bits)).collect(),
            output: vec![Wire::default(); n_outputs],
        }
    }
}

impl Component for DecoderN {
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
        for i in 0..self.n_bits {
            self.not_gates[i].input(&self.input[i].output());
        }

        let mut index = 0usize;
        for i in 0..self.n_bits {
            if self.input[i].output() {
                index |= 1usize << i;
            }
        }

        for output_index in 0..self.output.len() {
            let mut terms = Vec::with_capacity(self.n_bits);
            for bit in 0..self.n_bits {
                let value = if output_index & (1usize << bit) == 0 {
                    self.not_gates[bit].output()
                } else {
                    self.input[bit].output()
                };
                terms.push(value);
            }
            self.and_gates[output_index].input(&terms);
            let selected = self.and_gates[output_index].get_pin_output(0);
            self.output[output_index].input(&selected);
        }

        debug_assert!(self.output[index].output());
    }

    fn get_pin_count(&self) -> (usize, usize) {
        (self.n_bits, self.output.len())
    }
}

/// 1-2 decoder
///
/// | input | output |
/// | ----- | ------ |
/// | 0     | 10     |
/// | 1     | 01     |
#[derive(Debug, Default, Clone)]
pub struct Decoder1_2 {
    input: [Wire; 1],
    output: [Wire; 2],
    not_gate: NOTGate,
}

impl Component for Decoder1_2 {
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
        self.not_gate.input(&self.input[0].output());
        self.output[0].input(&self.not_gate.output());
        self.output[1].input(&self.input[0].output());
    }

    fn get_pin_count(&self) -> (usize, usize) {
        (1, 2)
    }
}

/// 2-4 decoder
///
/// | input | output |
/// | ----- | ------ |
/// | 00    | 1000   |
/// | 01    | 0100   |
/// | 10    | 0010   |
/// | 11    | 0001   |
#[derive(Debug, Default, Clone)]
pub struct Decoder2_4 {
    input: [Wire; 2],
    output: [Wire; 4],
    not_gate: [NOTGate; 2],
    and_gate: [ANDGate; 4],
}

impl Component for Decoder2_4 {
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
        self.not_gate[0].input(&self.input[0].output());
        self.not_gate[1].input(&self.input[1].output());
        self.and_gate[0].input(&self.not_gate[1].output(), &self.not_gate[0].output());
        self.and_gate[1].input(&self.not_gate[1].output(), &self.input[0].output());
        self.and_gate[2].input(&self.input[1].output(), &self.not_gate[0].output());
        self.and_gate[3].input(&self.input[1].output(), &self.input[0].output());
        self.output[0].input(&self.and_gate[0].output());
        self.output[1].input(&self.and_gate[1].output());
        self.output[2].input(&self.and_gate[2].output());
        self.output[3].input(&self.and_gate[3].output());
    }

    fn get_pin_count(&self) -> (usize, usize) {
        (2, 4)
    }
}

/// 3-8 decoder
///
/// | input | output |
/// | ----- | ------ |
/// | 000   | 10000000 |
/// | 001   | 01000000 |
/// | 010   | 00100000 |
/// | 011   | 00010000 |
/// | 100   | 00001000 |
/// | 101   | 00000100 |
/// | 110   | 00000010 |
/// | 111   | 00000001 |
///
/// if want to build more complex decoder, see
/// - [Circuit Design of 4 to 16 Decoder Using 3 to 8 Decoder](https://www.elprocus.com/designing-4-to-16-decoder-using-3-to-8-decoder/)
/// - [How can I construct a 8X256 decoder using 4X16 decoders only?](https://www.quora.com/How-can-I-construct-a-8X256-decoder-using-4X16-decoders-only)
#[derive(Debug, Clone)]
pub struct Decoder3_8 {
    input: [Wire; 3],
    output: [Wire; 8],
    decode1: Decoder2_4,
    decode2: Decoder2_4,
    enabler: [EnablerN; 2],
    not_gate: NOTGate,
}

impl Decoder3_8 {
    pub fn new() -> Self {
        Self {
            input: [Wire::default(); 3],
            output: [Wire::default(); 8],
            decode1: Decoder2_4::default(),
            decode2: Decoder2_4::default(),
            enabler: [EnablerN::new(4), EnablerN::new(4)],
            not_gate: NOTGate::default(),
        }
    }
}

impl Component for Decoder3_8 {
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
        let bool_vec = vec![self.input[0].output(), self.input[1].output()];
        self.decode1.input(&bool_vec);
        self.decode2.input(&bool_vec);
        self.not_gate.input(&self.input[2].output());

        let mut enable_vec_1 = self.decode1.output();
        enable_vec_1.push(self.not_gate.output());
        let mut enable_vec_2 = self.decode2.output();
        enable_vec_2.push(self.input[2].output());
        self.enabler[0].input(&enable_vec_1);
        self.enabler[1].input(&enable_vec_2);

        let half_len = self.output.len() / 2;
        let first_half = self.enabler[0].output();
        let second_half = self.enabler[1].output();
        for i in 0..half_len {
            self.output[i].input(&first_half[i]);
            self.output[i + half_len].input(&second_half[i]);
        }
    }

    fn get_pin_count(&self) -> (usize, usize) {
        (3, 8)
    }
}

#[cfg(test)]
mod tests {

    use super::*;
    use rstest::rstest;

    #[test]
    fn test_decoder_n_three_bits() {
        let mut decoder = DecoderN::new(3);
        decoder.input(&vec![true, false, true]);

        let mut expected = vec![false; 8];
        expected[5] = true;
        assert_eq!(decoder.output(), expected);
    }

    #[test]
    fn test_decoder_n_one_bit() {
        let mut decoder = DecoderN::new(1);
        decoder.input(&vec![false]);
        assert_eq!(decoder.output(), vec![true, false]);
        decoder.input(&vec![true]);
        assert_eq!(decoder.output(), vec![false, true]);
    }

    #[test]
    fn test_decoder_n_exhaustive_four_bit_truth_table() {
        let mut decoder = DecoderN::new(4);
        for value in 0usize..16 {
            let input = (0..4).map(|bit| value & (1 << bit) != 0).collect();
            decoder.input(&input);

            let output = decoder.output();
            assert_eq!(output.iter().filter(|bit| **bit).count(), 1);
            assert!(output[value]);
        }
    }

    #[test]
    #[should_panic(expected = "n_bits must be at least 1")]
    fn test_decoder_n_zero_bits_is_rejected() {
        let _ = DecoderN::new(0);
    }

    #[test]
    fn test_decoder1_2_default() {
        let decoder = Decoder1_2::default();
        assert_eq!(decoder.output(), vec![false, false]);
    }

    #[rstest]
    #[case(vec![true], vec![false, true])]
    #[case(vec![false], vec![true, false])]
    fn test_decoder1_2_with_truth_table(
        #[case] input: Vec<Potential>,
        #[case] output: Vec<Potential>,
    ) {
        let mut decoder = Decoder1_2::default();
        decoder.input(&input);
        assert_eq!(decoder.output(), output);
    }

    #[test]
    fn test_decoder2_4_default() {
        let decoder = Decoder2_4::default();
        assert_eq!(decoder.output(), vec![false, false, false, false]);
    }

    #[rstest]
    #[case(vec![false,false], vec![true, false,false,false])]
    #[case(vec![true,false], vec![false, true,false,false])]
    #[case(vec![false,true], vec![false, false,true,false])]
    #[case(vec![true,true], vec![false, false,false,true])]
    fn test_decoder2_4_with_truth_table(
        #[case] input: Vec<Potential>,
        #[case] output: Vec<Potential>,
    ) {
        let mut decoder = Decoder2_4::default();
        decoder.input(&input);
        assert_eq!(decoder.output(), output);
    }

    #[test]
    fn test_decoder3_8_default() {
        let decoder = Decoder3_8::new();
        assert_eq!(decoder.output(), vec![false; 8]);
    }

    #[rstest]
    #[case(vec![false, false, false], vec![true, false, false, false, false, false, false, false])]
    #[case(vec![true, false, false], vec![false, true, false, false, false, false, false, false])]
    #[case(vec![false, true, false], vec![false, false, true, false, false, false, false, false])]
    #[case(vec![true, true, false], vec![false, false, false, true, false, false, false, false])]
    #[case(vec![false, false, true], vec![false, false, false, false, true, false, false, false])]
    #[case(vec![true, false, true], vec![false, false, false, false, false, true, false, false])]
    #[case(vec![false, true, true], vec![false, false, false, false, false, false, true, false])]
    #[case(vec![true, true, true], vec![false, false, false, false, false, false, false, true])]
    fn test_decoder3_8_with_truth_table(
        #[case] input: Vec<Potential>,
        #[case] output: Vec<Potential>,
    ) {
        let mut decoder = Decoder3_8::new();
        decoder.input(&input);
        assert_eq!(decoder.output(), output);
    }
}
