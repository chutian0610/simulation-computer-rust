use simulation_computer_circuit::{ANDGate, Potential, Wire};
use simulation_computer_components::{
    big_gates::ORGateN, decoder::Decoder4_16, register::RegisterN, Component,
};

/// RAM: 256-byte Random Access Memory with a Memory Address Register (MAR).
///
/// ```ascii
///              data[0..8]
///                 │
///         ┌───────┴───────┐
/// set_mar─┤               ├─── data[0..8]
/// set_mem─┤     RAM       │
///  enable─┤  (256 bytes)  │
///         └───────────────┘
/// ```
///
/// # input layout
/// - pins 0..8: data bus (8 bits, little endian)
/// - pin 8: set MAR (write address into MAR)
/// - pin 9: set memory (while high, selected register follows the data bus)
/// - pin 10: enable memory (read data from selected address)
///
/// # output layout
/// - pins 0..8: data bus (8 bits, little endian)
///
/// When set memory is high, the selected register follows the data bus; when
/// it goes low, that value is retained. When enable is high, the selected
/// register is connected to the output bus. When enable is low, the output is
/// all zeros.
///
/// Internally, the book's design uses two 4×16 decoders to select one of
/// 256 registers arranged in a 16×16 grid. Each grid cell has one select AND
/// gate, one set AND gate, and one enable AND gate.
#[derive(Debug, Clone)]
pub struct RAM {
    input: Vec<Wire>,
    mar: RegisterN,
    row_decoder: Decoder4_16,
    column_decoder: Decoder4_16,
    cells: Vec<RegisterN>,
    select_gates: Vec<ANDGate>,
    set_gates: Vec<ANDGate>,
    enable_gates: Vec<ANDGate>,
    output_gates: Vec<ORGateN>,
    output: Vec<Wire>,
}

impl RAM {
    pub const N_BITS: usize = 8;
    pub const N_LOCATIONS: usize = 256;

    pub fn new() -> Self {
        Self {
            input: vec![Wire::default(); Self::N_BITS + 3],
            mar: RegisterN::new(Self::N_BITS),
            row_decoder: Decoder4_16::new(4),
            column_decoder: Decoder4_16::new(4),
            cells: (0..Self::N_LOCATIONS)
                .map(|_| RegisterN::new(Self::N_BITS))
                .collect(),
            select_gates: vec![ANDGate::default(); Self::N_LOCATIONS],
            set_gates: vec![ANDGate::default(); Self::N_LOCATIONS],
            enable_gates: vec![ANDGate::default(); Self::N_LOCATIONS],
            output_gates: (0..Self::N_BITS)
                .map(|_| ORGateN::new(Self::N_LOCATIONS))
                .collect(),
            output: vec![Wire::default(); Self::N_BITS],
        }
    }

    /// Get the current address stored in MAR as a u8.
    pub fn mar_address(&self) -> u8 {
        let mar_output: Vec<bool> = (0..Self::N_BITS)
            .map(|i| self.mar.get_pin_output(i))
            .collect();
        mar_output
            .iter()
            .enumerate()
            .fold(0u8, |acc, (i, &bit)| acc | ((bit as u8) << i))
    }
}

impl Default for RAM {
    fn default() -> Self {
        Self::new()
    }
}

impl Component for RAM {
    fn get_pin_count(&self) -> (usize, usize) {
        (Self::N_BITS + 3, Self::N_BITS)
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
        let data: Vec<Potential> = (0..Self::N_BITS).map(|i| self.input[i].output()).collect();
        let set_mar = self.input[Self::N_BITS].output();
        let set_mem = self.input[Self::N_BITS + 1].output();
        let enable_mem = self.input[Self::N_BITS + 2].output();

        // set_mar is an explicit address-load pulse. Capture the address here
        // and leave MAR untouched during ordinary read/write cycles.
        if set_mar {
            self.mar.set_pin_input(Self::N_BITS, &set_mar);
            self.mar.set_pin_input(Self::N_BITS + 1, &true);
            for (i, bit) in data.iter().enumerate() {
                self.mar.set_pin_input(i, bit);
            }
            self.mar.update_state();

            self.mar.set_pin_input(Self::N_BITS, &false);
            self.mar.update_state();
        }

        let mut row_input = Vec::with_capacity(4);
        let mut column_input = Vec::with_capacity(4);
        for bit in 0..4 {
            column_input.push(self.mar.get_pin_output(bit));
            row_input.push(self.mar.get_pin_output(4 + bit));
        }
        self.row_decoder.input(&row_input);
        self.column_decoder.input(&column_input);

        for address in 0..Self::N_LOCATIONS {
            let row = address / 16;
            let column = address % 16;

            self.select_gates[address].input(
                &self.row_decoder.get_pin_output(row),
                &self.column_decoder.get_pin_output(column),
            );
            let selected = self.select_gates[address].output();
            self.set_gates[address].input(&selected, &set_mem);
            self.enable_gates[address].input(&selected, &enable_mem);

            let cell = &mut self.cells[address];
            for (bit, value) in data.iter().enumerate() {
                cell.set_pin_input(bit, value);
            }
            cell.set_pin_input(Self::N_BITS, &self.set_gates[address].output());
            cell.set_pin_input(Self::N_BITS + 1, &self.enable_gates[address].output());
            cell.update_state();

            for bit in 0..Self::N_BITS {
                self.output_gates[bit].set_pin_input(address, &cell.get_pin_output(bit));
            }
        }

        for bit in 0..Self::N_BITS {
            self.output_gates[bit].update_state();
            self.output[bit].input(&self.output_gates[bit].get_pin_output(0));
        }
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
    fn test_ram_default() {
        let ram = RAM::new();
        assert_eq!(ram.output(), vec![false; 8]);
    }

    #[test]
    fn test_ram_write_and_read() {
        let mut ram = RAM::new();
        let address = 5u8;
        let value = 0x42u8;

        // Step 1: put address on bus, raise set_mar
        let mut input = bits_to_potentials(address);
        input.push(true); // set_mar
        input.push(false); // set_mem = 0
        input.push(false); // enable = 0
        ram.input(&input);

        // Step 2: lower set_mar (captures address 5 into MAR)
        let mut input = bits_to_potentials(address);
        input.push(false); // set_mar
        input.push(false); // set_mem = 0
        input.push(false); // enable = 0
        ram.input(&input);

        // Step 3: write value 0x42 to address 5
        let mut input = bits_to_potentials(value);
        input.push(false); // set_mar = 0
        input.push(true); // set_mem = 1
        input.push(false); // enable = 0
        ram.input(&input);

        // Step 4: lower set_mem while keeping the data stable.
        let mut input = bits_to_potentials(value);
        input.push(false); // set_mar = 0
        input.push(false); // set_mem = 0
        input.push(false); // enable = 0
        ram.input(&input);

        // Step 5: read from address 5 (MAR still points to 5)
        let mut input = bits_to_potentials(0x00);
        input.push(false); // set_mar = 0
        input.push(false); // set_mem = 0
        input.push(true); // enable = 1
        ram.input(&input);
        assert_eq!(potentials_to_bits(&ram.output()), value);
    }

    #[test]
    fn test_ram_read_disabled() {
        let mut ram = RAM::new();
        let address = 10u8;
        let value = 0xFFu8;

        // Put address on bus, raise set_mar
        let mut input = bits_to_potentials(address);
        input.push(true);
        input.push(false);
        input.push(false);
        ram.input(&input);

        // Lower set_mar (captures address 10)
        let mut input = bits_to_potentials(address);
        input.push(false);
        input.push(false);
        input.push(false);
        ram.input(&input);

        // Write 0xFF to address 10
        let mut input = bits_to_potentials(value);
        input.push(false);
        input.push(true);
        input.push(false);
        ram.input(&input);
        let mut input = bits_to_potentials(value);
        input.push(false);
        input.push(false);
        input.push(false);
        ram.input(&input);

        // Try to read with enable = 0 → output should be all zeros
        let mut input = bits_to_potentials(0x00);
        input.push(false);
        input.push(false);
        input.push(false);
        ram.input(&input);
        assert_eq!(ram.output(), vec![false; 8]);
    }

    #[test]
    fn test_ram_multiple_locations() {
        let mut ram = RAM::new();

        // Write 0x11 to address 1
        let mut input = bits_to_potentials(1u8);
        input.push(true);
        input.push(false);
        input.push(false);
        ram.input(&input);
        let mut input = bits_to_potentials(1u8);
        input.push(false);
        input.push(false);
        input.push(false);
        ram.input(&input);
        let mut input = bits_to_potentials(0x11u8);
        input.push(false);
        input.push(true);
        input.push(false);
        ram.input(&input);
        let mut input = bits_to_potentials(0x11u8);
        input.push(false);
        input.push(false);
        input.push(false);
        ram.input(&input);

        // Write 0x22 to address 200
        let mut input = bits_to_potentials(200u8);
        input.push(true);
        input.push(false);
        input.push(false);
        ram.input(&input);
        let mut input = bits_to_potentials(200u8);
        input.push(false);
        input.push(false);
        input.push(false);
        ram.input(&input);
        let mut input = bits_to_potentials(0x22u8);
        input.push(false);
        input.push(true);
        input.push(false);
        ram.input(&input);
        let mut input = bits_to_potentials(0x22u8);
        input.push(false);
        input.push(false);
        input.push(false);
        ram.input(&input);

        // Read address 1
        let mut input = bits_to_potentials(1u8);
        input.push(true);
        input.push(false);
        input.push(false);
        ram.input(&input);
        let mut input = bits_to_potentials(1u8);
        input.push(false);
        input.push(false);
        input.push(false);
        ram.input(&input);
        let mut input = bits_to_potentials(0x00);
        input.push(false);
        input.push(false);
        input.push(true);
        ram.input(&input);
        assert_eq!(potentials_to_bits(&ram.output()), 0x11);

        // Read address 200
        let mut input = bits_to_potentials(200u8);
        input.push(true);
        input.push(false);
        input.push(false);
        ram.input(&input);
        let mut input = bits_to_potentials(200u8);
        input.push(false);
        input.push(false);
        input.push(false);
        ram.input(&input);
        let mut input = bits_to_potentials(0x00);
        input.push(false);
        input.push(false);
        input.push(true);
        ram.input(&input);
        assert_eq!(potentials_to_bits(&ram.output()), 0x22);
    }

    #[test]
    fn test_ram_set_mem_is_level_sensitive() {
        let mut ram = RAM::new();
        let address = 7u8;

        let mut input = bits_to_potentials(address);
        input.extend([true, false, false]);
        ram.input(&input);
        let mut input = bits_to_potentials(address);
        input.extend([false, false, false]);
        ram.input(&input);

        let mut input = bits_to_potentials(0x11);
        input.extend([false, true, false]);
        ram.input(&input);
        let mut input = bits_to_potentials(0x11);
        input.extend([false, false, false]);
        ram.input(&input);

        // While set_mem remains high, the selected register follows the bus.
        let mut input = bits_to_potentials(0xAA);
        input.extend([false, true, true]);
        ram.input(&input);
        assert_eq!(potentials_to_bits(&ram.output()), 0xAA);

        // The bus must carry the final value while set_mem is high.
        let mut input = bits_to_potentials(0xBB);
        input.extend([false, true, true]);
        ram.input(&input);
        assert_eq!(potentials_to_bits(&ram.output()), 0xBB);

        // When set_mem falls, the selected register holds that value.
        let mut input = bits_to_potentials(0xBB);
        input.extend([false, false, false]);
        ram.input(&input);
        let mut input = bits_to_potentials(0);
        input.extend([false, false, true]);
        ram.input(&input);
        assert_eq!(potentials_to_bits(&ram.output()), 0xBB);
    }

    #[test]
    fn test_ram_read_does_not_overwrite_mar() {
        let mut ram = RAM::new();
        let address = 9u8;

        let mut input = bits_to_potentials(address);
        input.extend([true, false, false]);
        ram.input(&input);

        // A read cycle lowers set_mar but must leave the address register intact.
        let mut input = bits_to_potentials(0);
        input.extend([false, false, true]);
        ram.input(&input);
        assert_eq!(ram.mar_address(), address);
    }
}
