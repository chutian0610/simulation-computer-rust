use simulation_computer_circuit::{ANDGate, NOTGate, ORGate, Potential, Wire, XORGate};
use simulation_computer_components::{
    adder::RippleCarryAdderN, big_gates::ORGateN, decoder::Decoder3_8, enabler::EnablerN, Component,
};

/// Right shifter: shifts bits right by one position with carry.
///
/// In little-endian representation (index 0 = LSB):
/// out[0] = in[1], out[i] = in[i+1], out[n-1] = carry_in, carry_out = in[0]
#[derive(Debug, Clone)]
pub struct ShifterRightN {
    n_bits: usize,
    input: Vec<Wire>,
    output: Vec<Wire>,
}

impl ShifterRightN {
    pub fn new(n_bits: usize) -> Self {
        Self {
            n_bits,
            input: vec![Wire::default(); n_bits + 1],
            output: vec![Wire::default(); n_bits + 1],
        }
    }
}

impl Component for ShifterRightN {
    fn get_pin_count(&self) -> (usize, usize) {
        (self.n_bits + 1, self.n_bits + 1)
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
        let carry_in = self.input[self.n_bits].output();
        for i in 0..self.n_bits {
            let value = if i == self.n_bits - 1 {
                carry_in
            } else {
                self.input[i + 1].output()
            };
            self.output[i].input(&value);
        }
        let carry_out = self.input[0].output();
        self.output[self.n_bits].input(&carry_out);
    }
}

/// Left shifter: shifts bits left by one position with carry.
///
/// In little-endian representation (index 0 = LSB):
/// out[0] = carry_in, out[i] = in[i-1], carry_out = in[n-1]
#[derive(Debug, Clone)]
pub struct ShifterLeftN {
    n_bits: usize,
    input: Vec<Wire>,
    output: Vec<Wire>,
}

impl ShifterLeftN {
    pub fn new(n_bits: usize) -> Self {
        Self {
            n_bits,
            input: vec![Wire::default(); n_bits + 1],
            output: vec![Wire::default(); n_bits + 1],
        }
    }
}

impl Component for ShifterLeftN {
    fn get_pin_count(&self) -> (usize, usize) {
        (self.n_bits + 1, self.n_bits + 1)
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
        let carry_in = self.input[self.n_bits].output();
        for i in 0..self.n_bits {
            let value = if i == 0 {
                carry_in
            } else {
                self.input[i - 1].output()
            };
            self.output[i].input(&value);
        }
        let carry_out = self.input[self.n_bits - 1].output();
        self.output[self.n_bits].input(&carry_out);
    }
}

/// Notter: NOT each bit of the input.
#[derive(Debug, Clone)]
pub struct NotterN {
    n_bits: usize,
    input: Vec<Wire>,
    not_gates: Vec<NOTGate>,
    output: Vec<Wire>,
}

impl NotterN {
    pub fn new(n_bits: usize) -> Self {
        Self {
            n_bits,
            input: vec![Wire::default(); n_bits],
            not_gates: vec![NOTGate::default(); n_bits],
            output: vec![Wire::default(); n_bits],
        }
    }
}

impl Component for NotterN {
    fn get_pin_count(&self) -> (usize, usize) {
        (self.n_bits, self.n_bits)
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
        for i in 0..self.n_bits {
            self.not_gates[i].input(&self.input[i].output());
            self.output[i].input(&self.not_gates[i].output());
        }
    }
}

/// Ander: AND each bit of two inputs.
#[derive(Debug, Clone)]
pub struct AnderN {
    n_bits: usize,
    input: Vec<Wire>,
    and_gates: Vec<ANDGate>,
    output: Vec<Wire>,
}

impl AnderN {
    pub fn new(n_bits: usize) -> Self {
        Self {
            n_bits,
            input: vec![Wire::default(); n_bits * 2],
            and_gates: vec![ANDGate::default(); n_bits],
            output: vec![Wire::default(); n_bits],
        }
    }
}

impl Component for AnderN {
    fn get_pin_count(&self) -> (usize, usize) {
        (self.n_bits * 2, self.n_bits)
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
        for i in 0..self.n_bits {
            let a = self.input[i].output();
            let b = self.input[self.n_bits + i].output();
            self.and_gates[i].input(&a, &b);
            self.output[i].input(&self.and_gates[i].output());
        }
    }
}

/// Orer: OR each bit of two inputs.
#[derive(Debug, Clone)]
pub struct OrerN {
    n_bits: usize,
    input: Vec<Wire>,
    or_gates: Vec<ORGate>,
    output: Vec<Wire>,
}

impl OrerN {
    pub fn new(n_bits: usize) -> Self {
        Self {
            n_bits,
            input: vec![Wire::default(); n_bits * 2],
            or_gates: vec![ORGate::default(); n_bits],
            output: vec![Wire::default(); n_bits],
        }
    }
}

impl Component for OrerN {
    fn get_pin_count(&self) -> (usize, usize) {
        (self.n_bits * 2, self.n_bits)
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
        for i in 0..self.n_bits {
            let a = self.input[i].output();
            let b = self.input[self.n_bits + i].output();
            self.or_gates[i].input(&a, &b);
            self.output[i].input(&self.or_gates[i].output());
        }
    }
}

/// Xorer: XOR each bit of two inputs, plus comparator flags.
///
/// Output layout: first n_bits are XOR results, then equal flag, then a_larger flag.
#[derive(Debug, Clone)]
pub struct XorerN {
    n_bits: usize,
    input: Vec<Wire>,
    xor_gates: Vec<XORGate>,
    not_gates: Vec<NOTGate>,
    and_equal_gates: Vec<ANDGate>,
    candidate_larger_gates: Vec<ANDGate>,
    and_larger_gates: Vec<ANDGate>,
    not_b_gates: Vec<NOTGate>,
    or_larger_gates: Vec<ORGate>,
    output: Vec<Wire>,
}

impl XorerN {
    pub fn new(n_bits: usize) -> Self {
        Self {
            n_bits,
            input: vec![Wire::default(); n_bits * 2],
            xor_gates: vec![XORGate::default(); n_bits],
            not_gates: vec![NOTGate::default(); n_bits],
            and_equal_gates: vec![ANDGate::default(); n_bits],
            candidate_larger_gates: vec![ANDGate::default(); n_bits],
            and_larger_gates: vec![ANDGate::default(); n_bits],
            not_b_gates: vec![NOTGate::default(); n_bits],
            or_larger_gates: vec![ORGate::default(); n_bits],
            output: vec![Wire::default(); n_bits + 2],
        }
    }
}

impl Component for XorerN {
    fn get_pin_count(&self) -> (usize, usize) {
        (self.n_bits * 2, self.n_bits + 2)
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
        // Compute XOR for each bit
        for i in 0..self.n_bits {
            let a = self.input[i].output();
            let b = self.input[self.n_bits + i].output();
            self.xor_gates[i].input(&a, &b);
            self.output[i].input(&self.xor_gates[i].output());
            self.not_gates[i].input(&self.xor_gates[i].output());
            self.not_b_gates[i].input(&b);
        }

        // Comparator chain from MSB (bit n-1) down to LSB (bit 0).
        // The gate chains retain the same structure as the book's comparator:
        // equal bits are accumulated from the most-significant side, while a
        // larger candidate is accepted only when all higher bits were equal.
        let mut equal_so_far = true;
        let mut a_larger_so_far = false;

        for i in (0..self.n_bits).rev() {
            let equal_bit = self.not_gates[i].output();
            let a = self.input[i].output();
            let not_b = self.not_b_gates[i].output();
            self.candidate_larger_gates[i].input(&a, &not_b);
            let a_larger_bit = self.candidate_larger_gates[i].output();

            self.and_larger_gates[i].input(&equal_so_far, &a_larger_bit);
            self.or_larger_gates[i].input(&a_larger_so_far, &self.and_larger_gates[i].output());
            a_larger_so_far = self.or_larger_gates[i].output();

            self.and_equal_gates[i].input(&equal_so_far, &equal_bit);
            equal_so_far = self.and_equal_gates[i].output();
        }

        self.output[self.n_bits].input(&equal_so_far);
        self.output[self.n_bits + 1].input(&a_larger_so_far);
    }
}

/// ALU: Arithmetic and Logic Unit.
///
/// # input layout
/// - pins 0..n: input a (little endian)
/// - pins n..2n: input b (little endian)
/// - pin 2n: carry in
/// - pins 2n+1..2n+4: operation code (op[0..3])
///
/// # output layout
/// - pins 0..n: result c (little endian)
/// - pin n: carry out
/// - pin n+1: equal flag
/// - pin n+2: a larger flag
/// - pin n+3: zero flag (output is all zeros)
///
/// # operation codes
/// - 000: ADD
/// - 001: SHR
/// - 010: SHL
/// - 011: NOT
/// - 100: AND
/// - 101: OR
/// - 110: XOR
/// - 111: CMP (no bus output, only flags)
#[derive(Debug, Clone)]
pub struct ALU {
    n_bits: usize,
    input: Vec<Wire>,
    shifter_right: ShifterRightN,
    shifter_left: ShifterLeftN,
    notter: NotterN,
    ander: AnderN,
    orer: OrerN,
    xorer: XorerN,
    adder: RippleCarryAdderN,
    decoder: Decoder3_8,
    enablers: Vec<EnablerN>,
    output: Vec<Wire>,
}

impl ALU {
    pub fn new(n_bits: usize) -> Self {
        Self {
            n_bits,
            input: vec![Wire::default(); n_bits * 2 + 4],
            shifter_right: ShifterRightN::new(n_bits),
            shifter_left: ShifterLeftN::new(n_bits),
            notter: NotterN::new(n_bits),
            ander: AnderN::new(n_bits),
            orer: OrerN::new(n_bits),
            xorer: XorerN::new(n_bits),
            adder: RippleCarryAdderN::new(n_bits),
            decoder: Decoder3_8::new(),
            enablers: vec![EnablerN::new(n_bits); 7],
            output: vec![Wire::default(); n_bits + 4],
        }
    }
}

impl Component for ALU {
    fn get_pin_count(&self) -> (usize, usize) {
        (self.n_bits * 2 + 4, self.n_bits + 4)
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
        let n = self.n_bits;

        // Extract inputs
        let a: Vec<Potential> = (0..n).map(|i| self.input[i].output()).collect();
        let b: Vec<Potential> = (n..2 * n).map(|i| self.input[i].output()).collect();
        let carry_in = self.input[2 * n].output();
        let op: Vec<Potential> = (2 * n + 1..2 * n + 4)
            .map(|i| self.input[i].output())
            .collect();

        // Feed all sub-components
        // Shifter right: input + carry_in
        for i in 0..n {
            self.shifter_right.set_pin_input(i, &a[i]);
        }
        self.shifter_right.set_pin_input(n, &carry_in);

        // Shifter left: input + carry_in
        for i in 0..n {
            self.shifter_left.set_pin_input(i, &a[i]);
        }
        self.shifter_left.set_pin_input(n, &carry_in);

        // Notter: input a
        for i in 0..n {
            self.notter.set_pin_input(i, &a[i]);
        }

        // Ander, Orer, Xorer: input a + b
        for i in 0..n {
            self.ander.set_pin_input(i, &a[i]);
            self.ander.set_pin_input(n + i, &b[i]);
            self.orer.set_pin_input(i, &a[i]);
            self.orer.set_pin_input(n + i, &b[i]);
            self.xorer.set_pin_input(i, &a[i]);
            self.xorer.set_pin_input(n + i, &b[i]);
        }

        // Adder: carry_in + a + b
        self.adder.set_pin_input(0, &carry_in);
        for i in 0..n {
            self.adder.set_pin_input(1 + i, &a[i]);
            self.adder.set_pin_input(1 + n + i, &b[i]);
        }

        // Decoder: op bits
        for i in 0..3 {
            self.decoder.set_pin_input(i, &op[i]);
        }

        // Update all sub-components
        self.shifter_right.update_state();
        self.shifter_left.update_state();
        self.notter.update_state();
        self.ander.update_state();
        self.orer.update_state();
        self.xorer.update_state();
        self.adder.update_state();
        self.decoder.update_state();

        // Enable each operation through its enabler
        // decoder output i enables operation i (ADD=0, SHR=1, SHL=2, NOT=3, AND=4, OR=5, XOR=6)
        // decoder output 7 (CMP) enables nothing
        let decode: Vec<Potential> = (0..8).map(|i| self.decoder.get_pin_output(i)).collect();

        let adder_out: Vec<Potential> = (0..n).map(|i| self.adder.get_pin_output(i)).collect();
        let shr_out: Vec<Potential> = (0..n)
            .map(|i| self.shifter_right.get_pin_output(i))
            .collect();
        let shl_out: Vec<Potential> = (0..n)
            .map(|i| self.shifter_left.get_pin_output(i))
            .collect();
        let not_out: Vec<Potential> = (0..n).map(|i| self.notter.get_pin_output(i)).collect();
        let and_out: Vec<Potential> = (0..n).map(|i| self.ander.get_pin_output(i)).collect();
        let or_out: Vec<Potential> = (0..n).map(|i| self.orer.get_pin_output(i)).collect();
        let xor_out: Vec<Potential> = (0..n).map(|i| self.xorer.get_pin_output(i)).collect();

        let ops_data: [Vec<Potential>; 7] = [
            adder_out, shr_out, shl_out, not_out, and_out, or_out, xor_out,
        ];

        for (op_idx, data) in ops_data.iter().enumerate() {
            let mut enable_input = data.clone();
            enable_input.push(decode[op_idx]);
            self.enablers[op_idx].input(&enable_input);
        }

        // OR all enabled outputs together for each bit
        for i in 0..n {
            let mut or_n = ORGateN::new(7);
            for op_idx in 0..7 {
                or_n.set_pin_input(op_idx, &self.enablers[op_idx].get_pin_output(i));
            }
            or_n.update_state();
            self.output[i].input(&or_n.output()[0]);
        }

        // Carry out: selected from adder, shr, shl
        let adder_carry = self.adder.get_pin_output(n);
        let shr_carry = self.shifter_right.get_pin_output(n);
        let shl_carry = self.shifter_left.get_pin_output(n);

        let mut carry_or = ORGateN::new(3);
        // AND each carry with its decoder output
        let mut and_adder = ANDGate::default();
        and_adder.input(&adder_carry, &decode[0]);
        let mut and_shr = ANDGate::default();
        and_shr.input(&shr_carry, &decode[1]);
        let mut and_shl = ANDGate::default();
        and_shl.input(&shl_carry, &decode[2]);
        carry_or.set_pin_input(0, &and_adder.output());
        carry_or.set_pin_input(1, &and_shr.output());
        carry_or.set_pin_input(2, &and_shl.output());
        carry_or.update_state();
        self.output[n].input(&carry_or.output()[0]);

        // Comparator flags: always available from xorer
        let equal = self.xorer.get_pin_output(n);
        let a_larger = self.xorer.get_pin_output(n + 1);
        self.output[n + 1].input(&equal);
        self.output[n + 2].input(&a_larger);

        // Zero flag: output is all zeros
        let mut zero_or = ORGateN::new(n);
        for i in 0..n {
            zero_or.set_pin_input(i, &self.output[i].output());
        }
        zero_or.update_state();
        let mut zero_not = NOTGate::default();
        zero_not.input(&zero_or.output()[0]);
        self.output[n + 3].input(&zero_not.output());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bits_to_potentials(value: u8) -> Vec<Potential> {
        (0..8).map(|i| (value >> i) & 1 == 1).collect()
    }

    fn potentials_to_bits(data: &[Potential]) -> u8 {
        data.iter()
            .enumerate()
            .fold(0u8, |acc, (i, &bit)| acc | ((bit as u8) << i))
    }

    #[test]
    fn test_shifter_right() {
        let mut shifter = ShifterRightN::new(8);
        // input: 0100 0010 (0x42, little-endian: bit1=1, bit6=1)
        // carry_in: 0
        // expected: 0010 0001 (0x21), carry_out: 0 (bit0 was 0)
        let input = bits_to_potentials(0x42);
        let mut full_input = input.clone();
        full_input.push(false);
        shifter.input(&full_input);
        assert_eq!(potentials_to_bits(&shifter.output()[0..8]), 0x21);
        assert_eq!(shifter.output()[8], false);
    }

    #[test]
    fn test_shifter_right_carry_in() {
        let mut shifter = ShifterRightN::new(8);
        let input = bits_to_potentials(0x42);
        let mut full_input = input.clone();
        full_input.push(true); // carry_in = 1, fills MSB
        shifter.input(&full_input);
        assert_eq!(potentials_to_bits(&shifter.output()[0..8]), 0xA1);
    }

    #[test]
    fn test_shifter_left() {
        let mut shifter = ShifterLeftN::new(8);
        let input = bits_to_potentials(0x42);
        let mut full_input = input.clone();
        full_input.push(false); // carry_in = 0
        shifter.input(&full_input);
        assert_eq!(potentials_to_bits(&shifter.output()[0..8]), 0x84);
        assert_eq!(shifter.output()[8], false); // bit7 was 0
    }

    #[test]
    fn test_shifter_left_carry_out() {
        let mut shifter = ShifterLeftN::new(8);
        let input = bits_to_potentials(0xC2); // bit7 = 1
        let mut full_input = input.clone();
        full_input.push(false);
        shifter.input(&full_input);
        assert_eq!(potentials_to_bits(&shifter.output()[0..8]), 0x84);
        assert_eq!(shifter.output()[8], true); // bit7 was 1, shifted out
    }

    #[test]
    fn test_notter() {
        let mut notter = NotterN::new(8);
        notter.input(&bits_to_potentials(0x68));
        assert_eq!(potentials_to_bits(&notter.output()), 0x97);
    }

    #[test]
    fn test_ander() {
        let mut ander = AnderN::new(8);
        let mut input = bits_to_potentials(0x65); // a
        input.extend(bits_to_potentials(0xDF)); // b
        ander.input(&input);
        assert_eq!(potentials_to_bits(&ander.output()), 0x45);
    }

    #[test]
    fn test_orer() {
        let mut orer = OrerN::new(8);
        let mut input = bits_to_potentials(0x45); // a
        input.extend(bits_to_potentials(0x20)); // b
        orer.input(&input);
        assert_eq!(potentials_to_bits(&orer.output()), 0x65);
    }

    #[test]
    fn test_xorer() {
        let mut xorer = XorerN::new(8);
        let mut input = bits_to_potentials(0x0F);
        input.extend(bits_to_potentials(0x0F));
        xorer.input(&input);
        let result = xorer.output();
        assert_eq!(potentials_to_bits(&result[0..8]), 0x00);
        assert_eq!(result[8], true); // equal
        assert_eq!(result[9], false); // a not larger
    }

    #[test]
    fn test_xorer_a_larger() {
        let mut xorer = XorerN::new(8);
        let mut input = bits_to_potentials(0x20); // a = 32
        input.extend(bits_to_potentials(0x1F)); // b = 31
        xorer.input(&input);
        let result = xorer.output();
        assert_eq!(result[8], false); // not equal
        assert_eq!(result[9], true); // a larger
    }

    #[test]
    fn test_alu_add() {
        let mut alu = ALU::new(8);
        let mut input = bits_to_potentials(0x05); // a = 5
        input.extend(bits_to_potentials(0x03)); // b = 3
        input.push(false); // carry_in = 0
        input.extend(vec![false, false, false]); // op = 000 (ADD)
        alu.input(&input);
        let result = alu.output();
        assert_eq!(potentials_to_bits(&result[0..8]), 0x08);
        assert_eq!(result[8], false); // no carry
    }

    #[test]
    fn test_alu_add_overflow() {
        let mut alu = ALU::new(8);
        let mut input = bits_to_potentials(0xFF); // a = 255
        input.extend(bits_to_potentials(0x01)); // b = 1
        input.push(false); // carry_in = 0
        input.extend(vec![false, false, false]); // op = 000 (ADD)
        alu.input(&input);
        let result = alu.output();
        assert_eq!(potentials_to_bits(&result[0..8]), 0x00);
        assert_eq!(result[8], true); // carry out
        assert_eq!(result[11], true); // zero flag
    }

    #[test]
    fn test_alu_supports_one_bit_width() {
        let mut alu = ALU::new(1);
        alu.input(&vec![true, false, false, false, false, false]);
        let result = alu.output();
        assert_eq!(result[0], true);
        assert!(!result[1]);
    }

    #[test]
    fn test_alu_shr() {
        let mut alu = ALU::new(8);
        let mut input = bits_to_potentials(0x42);
        input.extend(bits_to_potentials(0x00)); // b not used
        input.push(false); // carry_in = 0
        input.extend(vec![true, false, false]); // op = 001 (SHR)
        alu.input(&input);
        let result = alu.output();
        assert_eq!(potentials_to_bits(&result[0..8]), 0x21);
    }

    #[test]
    fn test_alu_shl() {
        let mut alu = ALU::new(8);
        let mut input = bits_to_potentials(0x42);
        input.extend(bits_to_potentials(0x00));
        input.push(false); // carry_in = 0
        input.extend(vec![false, true, false]); // op = 010 (SHL)
        alu.input(&input);
        let result = alu.output();
        assert_eq!(potentials_to_bits(&result[0..8]), 0x84);
    }

    #[test]
    fn test_alu_not() {
        let mut alu = ALU::new(8);
        let mut input = bits_to_potentials(0x68);
        input.extend(bits_to_potentials(0x00));
        input.push(false);
        input.extend(vec![true, true, false]); // op = 011 (NOT)
        alu.input(&input);
        let result = alu.output();
        assert_eq!(potentials_to_bits(&result[0..8]), 0x97);
    }

    #[test]
    fn test_alu_and() {
        let mut alu = ALU::new(8);
        let mut input = bits_to_potentials(0x65);
        input.extend(bits_to_potentials(0xDF));
        input.push(false);
        input.extend(vec![false, false, true]); // op = 100 (AND)
        alu.input(&input);
        let result = alu.output();
        assert_eq!(potentials_to_bits(&result[0..8]), 0x45);
    }

    #[test]
    fn test_alu_or() {
        let mut alu = ALU::new(8);
        let mut input = bits_to_potentials(0x45);
        input.extend(bits_to_potentials(0x20));
        input.push(false);
        input.extend(vec![true, false, true]); // op = 101 (OR)
        alu.input(&input);
        let result = alu.output();
        assert_eq!(potentials_to_bits(&result[0..8]), 0x65);
    }

    #[test]
    fn test_alu_xor() {
        let mut alu = ALU::new(8);
        let mut input = bits_to_potentials(0x0F);
        input.extend(bits_to_potentials(0xF0));
        input.push(false);
        input.extend(vec![false, true, true]); // op = 110 (XOR)
        alu.input(&input);
        let result = alu.output();
        assert_eq!(potentials_to_bits(&result[0..8]), 0xFF);
    }

    #[test]
    fn test_alu_cmp() {
        let mut alu = ALU::new(8);
        let mut input = bits_to_potentials(0x20); // a = 32
        input.extend(bits_to_potentials(0x1F)); // b = 31
        input.push(false);
        input.extend(vec![true, true, true]); // op = 111 (CMP)
        alu.input(&input);
        let result = alu.output();
        assert_eq!(potentials_to_bits(&result[0..8]), 0x00); // no bus output
        assert_eq!(result[9], false); // not equal
        assert_eq!(result[10], true); // a larger
    }
}
