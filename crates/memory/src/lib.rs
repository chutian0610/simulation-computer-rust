use simulation_computer_circuit::{ANDGate, Potential, Wire};
use simulation_computer_components::{register::RegisterN, Component};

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
/// - pin 9: set memory (write data into selected address)
/// - pin 10: enable memory (read data from selected address)
///
/// # output layout
/// - pins 0..8: data bus (8 bits, little endian)
///
/// When enable is high, the output is the data at the address stored in MAR.
/// When enable is low, the output is all zeros.
///
/// Internally, the book's design uses two 4×16 decoders to select one of
/// 256 registers arranged in a 16×16 grid. For simulation, the address is
/// extracted from MAR and used to index the storage array directly.
#[derive(Debug, Clone)]
pub struct RAM {
    input: Vec<Wire>,
    mar: RegisterN,
    prev_set_mem: bool,
    storage: Vec<Vec<bool>>,
    address_and_gates: Vec<Vec<ANDGate>>,
    output: Vec<Wire>,
}

impl RAM {
    pub const N_BITS: usize = 8;
    pub const N_LOCATIONS: usize = 256;

    pub fn new() -> Self {
        Self {
            input: vec![Wire::default(); Self::N_BITS + 3],
            mar: RegisterN::new(Self::N_BITS),
            prev_set_mem: false,
            storage: vec![vec![false; Self::N_BITS]; Self::N_LOCATIONS],
            address_and_gates: vec![vec![ANDGate::default(); Self::N_BITS]; Self::N_LOCATIONS],
            output: vec![Wire::default(); Self::N_BITS],
        }
    }

    /// Convert the MAR output (little-endian potentials) to a location index.
    fn mar_to_index(&self) -> usize {
        let mut index = 0usize;
        for i in 0..Self::N_BITS {
            if self.mar.get_pin_output(i) {
                index |= 1 << i;
            }
        }
        index
    }

    /// Get the current address stored in MAR as a u8.
    pub fn mar_address(&self) -> u8 {
        let mar_output: Vec<bool> = (0..Self::N_BITS).map(|i| self.mar.get_pin_output(i)).collect();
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

        // Capture data into selected location when set_mem is high
        let index = self.mar_to_index();
        if self.prev_set_mem && !set_mem {
            for i in 0..Self::N_BITS {
                self.storage[index][i] = data[i];
            }
        }
        self.prev_set_mem = set_mem;

        // Enable selected location onto output when enable_mem is high
        for i in 0..Self::N_BITS {
            let selected_bit = self.storage[index][i];
            self.address_and_gates[index][i].input(&selected_bit, &enable_mem);
            self.output[i].input(&self.address_and_gates[index][i].output());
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
    fn test_ram_set_mem_captures_on_falling_edge() {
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

        // Changing the data while set_mem remains high must not write yet.
        let mut input = bits_to_potentials(0xAA);
        input.extend([false, true, true]);
        ram.input(&input);
        assert_eq!(potentials_to_bits(&ram.output()), 0x11);

        // The new value is captured when set_mem falls.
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
