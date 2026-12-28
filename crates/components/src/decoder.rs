use simulation_computer_circuit::{ANDGate, NOTGate, Potential, Wire};
use crate::Component;
use crate::enabler::EnablerN;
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
