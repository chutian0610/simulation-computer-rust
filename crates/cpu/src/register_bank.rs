use simulation_computer_circuit::{Potential, Wire};
use simulation_computer_components::{big_gates::ORGateN, register::RegisterN, Component};

pub(crate) const R0: usize = 0;
pub(crate) const R1: usize = 1;
pub(crate) const R2: usize = 2;
pub(crate) const R3: usize = 3;
pub(crate) const ACC: usize = 4;
pub(crate) const TMP: usize = 5;
pub(crate) const IAR: usize = 6;
pub(crate) const IR: usize = 7;

const N_REGISTERS: usize = 8;
const N_FLAGS: usize = 4;
const N_BUS_SOURCES: usize = 7;

/// The CPU's register bank and shared bus.
///
/// The six bus-connected CPU registers, RAM output, and Bus 1 are combined by
/// an OR tree for each bus bit. Register state is held by `RegisterN`, so the
/// CPU integration layer does not need a parallel `u8` storage path.
#[derive(Debug, Clone)]
pub(crate) struct RegisterBank {
    registers: [RegisterN; N_REGISTERS],
    flags: RegisterN,
    bus: [Wire; 8],
    bus_gates: [ORGateN; 8],
}

impl RegisterBank {
    pub(crate) fn new() -> Self {
        Self {
            registers: std::array::from_fn(|_| RegisterN::new(8)),
            flags: RegisterN::new(N_FLAGS),
            bus: [Wire::default(); 8],
            bus_gates: std::array::from_fn(|_| ORGateN::new(N_BUS_SOURCES)),
        }
    }

    pub(crate) fn capture_register(&mut self, register: usize, data: &[Potential]) {
        assert_eq!(data.len(), 8);
        let target = &mut self.registers[register];
        for (position, bit) in data.iter().enumerate() {
            target.set_pin_input(position, bit);
        }
        target.set_pin_input(8, &true);
        target.update_state();
        target.set_pin_input(8, &false);
        target.update_state();
    }

    pub(crate) fn read_register(&mut self, register: usize) -> Vec<Potential> {
        let target = &mut self.registers[register];
        target.set_pin_input(9, &true);
        target.update_state();
        let output = (0..8)
            .map(|position| target.get_pin_output(position))
            .collect();
        target.set_pin_input(9, &false);
        target.update_state();
        output
    }

    pub(crate) fn capture_flags(&mut self, data: &[Potential]) {
        assert_eq!(data.len(), N_FLAGS);
        for (position, bit) in data.iter().enumerate() {
            self.flags.set_pin_input(position, bit);
        }
        self.flags.set_pin_input(N_FLAGS, &true);
        self.flags.update_state();
        self.flags.set_pin_input(N_FLAGS, &false);
        self.flags.update_state();
    }

    pub(crate) fn read_flags(&mut self) -> [Potential; N_FLAGS] {
        self.flags.set_pin_input(N_FLAGS + 1, &true);
        self.flags.update_state();
        let output = std::array::from_fn(|position| self.flags.get_pin_output(position));
        self.flags.set_pin_input(N_FLAGS + 1, &false);
        self.flags.update_state();
        output
    }

    pub(crate) fn compute_bus(
        &mut self,
        register_enables: [bool; 6],
        ram_output: &[Potential],
    ) -> Vec<Potential> {
        assert_eq!(ram_output.len(), 8);

        let source_registers = [R0, R1, R2, R3, ACC, IAR];
        for (source, register) in source_registers.into_iter().enumerate() {
            self.registers[register].set_pin_input(9, &register_enables[source]);
            self.registers[register].update_state();
        }
        self.registers[TMP].set_pin_input(9, &false);
        self.registers[TMP].update_state();
        self.registers[IR].set_pin_input(9, &false);
        self.registers[IR].update_state();

        for bit in 0..8 {
            self.bus_gates[bit].set_pin_input(0, &self.registers[R0].get_pin_output(bit));
            self.bus_gates[bit].set_pin_input(1, &self.registers[R1].get_pin_output(bit));
            self.bus_gates[bit].set_pin_input(2, &self.registers[R2].get_pin_output(bit));
            self.bus_gates[bit].set_pin_input(3, &self.registers[R3].get_pin_output(bit));
            self.bus_gates[bit].set_pin_input(4, &self.registers[ACC].get_pin_output(bit));
            self.bus_gates[bit].set_pin_input(5, &self.registers[IAR].get_pin_output(bit));
            self.bus_gates[bit].set_pin_input(6, &ram_output[bit]);
            self.bus_gates[bit].update_state();
            self.bus[bit].input(&self.bus_gates[bit].get_pin_output(0));
        }

        self.bus.iter().map(Wire::output).collect()
    }
}
