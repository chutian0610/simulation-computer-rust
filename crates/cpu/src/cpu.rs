//! CPU: the complete processor connecting registers, ALU, RAM, and control unit.
//!
//! Each call to `step()` executes one step of the instruction cycle.
//! After 7 steps, one complete instruction has been fetched and executed.

use crate::control_unit::{ControlSignals, ControlUnit};
use crate::register_bank::{RegisterBank, ACC, IAR, IR, R0, R1, R2, R3, TMP};
use simulation_computer_alu::ALU;
use simulation_computer_circuit::Wire;
use simulation_computer_components::bus1::Bus1;
use simulation_computer_components::Component;
use simulation_computer_memory::RAM;
use simulation_computer_stepper::Stepper;

/// The CPU's 4 flag bits: [carry, a_larger, equal, zero].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Flags {
    pub carry: bool,
    pub a_larger: bool,
    pub equal: bool,
    pub zero: bool,
}

/// The complete CPU.
#[derive(Debug, Clone)]
pub struct CPU {
    // Bus
    bus: Vec<Wire>,

    // Components
    registers: RegisterBank,
    ram: RAM,
    alu: ALU,
    bus1: Bus1,
    stepper: Stepper,
    control_unit: ControlUnit,

    // Whether the CPU is running
    pub running: bool,
}

impl CPU {
    pub fn new() -> Self {
        Self {
            bus: vec![Wire::default(); 8],
            registers: RegisterBank::new(),
            ram: RAM::new(),
            alu: ALU::new(8),
            bus1: Bus1::new(8),
            stepper: Stepper::new(),
            control_unit: ControlUnit::new(),
            running: true,
        }
    }

    /// Load a program into RAM starting at the given address.
    pub fn load_program(&mut self, address: u8, program: &[u8]) {
        for (offset, &byte) in program.iter().enumerate() {
            let addr = address.wrapping_add(offset as u8);
            self.write_ram(addr, byte);
        }
    }

    /// Directly write a byte to RAM at the given address (setup only).
    pub fn write_ram(&mut self, address: u8, value: u8) {
        self.write_ram_bits(address, &Self::u8_to_potentials(value));
    }

    /// Directly read a byte from RAM at the given address (debug only).
    pub fn read_ram(&mut self, address: u8) -> u8 {
        // Set MAR
        let addr_bits = Self::u8_to_potentials(address);
        let mut input = addr_bits.clone();
        input.push(true);
        input.push(false);
        input.push(false);
        self.ram.input(&input);

        // Lower set_mar
        let mut input = addr_bits.clone();
        input.push(false);
        input.push(false);
        input.push(false);
        self.ram.input(&input);

        // Enable read
        let mut input = vec![false; 8];
        input.push(false);
        input.push(false);
        input.push(true);
        self.ram.input(&input);

        let output: Vec<bool> = (0..8).map(|i| self.ram.get_pin_output(i)).collect();
        Self::potentials_to_u8(&output)
    }

    /// Write a general-purpose register through its `RegisterN` circuit.
    pub fn write_register(&mut self, register: usize, value: u8) {
        self.registers
            .capture_register(register, &Self::u8_to_potentials(value));
    }

    /// Read a general-purpose register through its output-enable circuit.
    pub fn read_register(&mut self, register: usize) -> u8 {
        Self::potentials_to_u8(&self.registers.read_register(register))
    }

    /// Write the four status bits through the flags register circuit.
    pub fn write_flags(&mut self, flags: Flags) {
        self.registers
            .capture_flags(&[flags.carry, flags.a_larger, flags.equal, flags.zero]);
    }

    /// Read the four status bits through the flags register circuit.
    pub fn read_flags(&mut self) -> Flags {
        let flags = self.registers.read_flags();
        Flags {
            carry: flags[0],
            a_larger: flags[1],
            equal: flags[2],
            zero: flags[3],
        }
    }

    /// Execute one step of the instruction cycle.
    pub fn step(&mut self) {
        if !self.running {
            return;
        }

        let step = self.stepper.current_step();
        let ir = self.registers.read_register(IR);
        let flags = self.registers.read_flags();
        self.control_unit.set_ir_bits(&ir);
        self.control_unit.set_step(step);
        self.control_unit.set_flags(&flags);
        self.control_unit.update_state();
        let signals = self.control_unit.signals();

        // Phase 1: determine bus value from enabled source
        self.compute_bus(&signals);

        // Phase 2: compute ALU result (always runs, uses bus + tmp/bus1)
        let alu_result = self.compute_alu(&signals);

        // Phase 3: RAM access (if MAR is being set this step)
        self.update_ram(&signals);

        // Phase 4: execute captures
        self.execute_captures(&signals, alu_result);

        // Phase 5: advance stepper
        self.stepper.tick();
    }

    /// Run until the specified number of instructions have completed.
    pub fn run_instructions(&mut self, count: usize) {
        for _ in 0..count {
            for _ in 0..Stepper::N_STEPS {
                self.step();
            }
        }
    }

    /// Compute what value is on the shared bus this step.
    fn compute_bus(&mut self, signals: &ControlSignals) {
        self.bus1.set_pin_input(0, &signals.enable_bus1);
        self.bus1.update_state();

        let ram_output = self.ram_output(signals.enable_ram);
        let bits = self.registers.compute_bus(
            [
                signals.enable_r0,
                signals.enable_r1,
                signals.enable_r2,
                signals.enable_r3,
                signals.enable_acc,
                signals.enable_iar,
            ],
            &ram_output,
        );
        self.bus = bits.into_iter().map(Wire::new).collect();
    }

    /// Compute the ALU result using the current bus value and TMP or Bus1.
    fn compute_alu(&mut self, signals: &ControlSignals) -> (Vec<bool>, [bool; 4]) {
        let b = if signals.enable_bus1 {
            self.bus1.output()
        } else {
            self.registers.read_register(TMP)
        };

        for (index, bit) in self.bus_bits().into_iter().enumerate() {
            self.alu.set_pin_input(index, &bit);
        }
        for (index, bit) in b.into_iter().enumerate() {
            self.alu.set_pin_input(8 + index, &bit);
        }
        let carry = self.registers.read_flags()[0];
        self.alu.set_pin_input(16, &carry);
        for (index, bit) in signals.alu_op.iter().enumerate() {
            self.alu.set_pin_input(17 + index, bit);
        }
        self.alu.update_state();

        let result = (0..8)
            .map(|index| self.alu.get_pin_output(index))
            .collect::<Vec<_>>();
        let flags = [
            self.alu.get_pin_output(8),
            self.alu.get_pin_output(10),
            self.alu.get_pin_output(9),
            self.alu.get_pin_output(11),
        ];

        (result, flags)
    }

    /// Update RAM based on control signals after the bus has been resolved.
    fn update_ram(&mut self, signals: &ControlSignals) {
        let bus = self.bus_bits();

        if signals.set_mar {
            self.set_mar_internal(&bus);
        }

        if signals.set_ram {
            let address = self.get_mar_address();
            self.write_ram_bits(address, &bus);
        }
    }

    /// Get the current address from RAM's internal MAR.
    fn get_mar_address(&self) -> u8 {
        self.ram.mar_address()
    }

    /// Execute register/memory captures based on control signals.
    fn execute_captures(&mut self, signals: &ControlSignals, alu_result: (Vec<bool>, [bool; 4])) {
        let bus = self.bus_bits();

        // Set IR: instruction is loaded
        if signals.set_ir {
            self.registers.capture_register(IR, &bus);
        }

        // Set IAR
        if signals.set_iar {
            // For JumpIf step 6, check the flag condition first
            if signals.jump_condition.is_some() {
                if signals.jump_condition_met {
                    // Jump taken: bus value (from RAM) goes to IAR
                    self.registers.capture_register(IAR, &bus);
                }
                // If not taken, IAR was already set in step 5 to point to next instruction
            } else {
                self.registers.capture_register(IAR, &bus);
            }
        }

        // Set TMP
        if signals.set_tmp {
            self.registers.capture_register(TMP, &bus);
        }

        // Set ACC
        if signals.set_acc {
            self.registers.capture_register(ACC, &alu_result.0);
        }

        // Set FLAG
        if signals.set_flag {
            self.registers.capture_flags(&alu_result.1);
        }

        // Set general purpose registers
        if signals.set_r0 {
            self.registers.capture_register(R0, &bus);
        }
        if signals.set_r1 {
            self.registers.capture_register(R1, &bus);
        }
        if signals.set_r2 {
            self.registers.capture_register(R2, &bus);
        }
        if signals.set_r3 {
            self.registers.capture_register(R3, &bus);
        }
    }

    /// Set RAM's internal MAR to the given address.
    fn set_mar_internal(&mut self, address: &[bool]) {
        let mut input = address.to_vec();
        input.push(true); // set_mar
        input.push(false); // set_mem
        input.push(false); // enable
        self.ram.input(&input);

        // Lower set_mar to capture
        let mut input = address.to_vec();
        input.push(false);
        input.push(false);
        input.push(false);
        self.ram.input(&input);
    }

    fn write_ram_bits(&mut self, address: u8, value: &[bool]) {
        self.set_mar_internal(&Self::u8_to_potentials(address));

        let mut input = value.to_vec();
        input.push(false); // set_mar = 0
        input.push(true); // set_mem = 1
        input.push(false); // enable = 0
        self.ram.input(&input);

        let mut input = value.to_vec();
        input.push(false);
        input.push(false);
        input.push(false);
        self.ram.input(&input);
    }

    fn ram_output(&mut self, enable: bool) -> Vec<bool> {
        let mut input = vec![false; 8];
        input.push(false); // set_mar = 0
        input.push(false); // set_mem = 0
        input.push(enable);
        self.ram.input(&input);
        (0..8).map(|index| self.ram.get_pin_output(index)).collect()
    }

    fn bus_bits(&self) -> Vec<bool> {
        self.bus.iter().map(Wire::output).collect()
    }

    fn u8_to_potentials(value: u8) -> Vec<bool> {
        (0..8).map(|i| (value >> i) & 1 == 1).collect()
    }

    fn potentials_to_u8(data: &[bool]) -> u8 {
        data.iter()
            .enumerate()
            .fold(0u8, |acc, (i, &bit)| acc | ((bit as u8) << i))
    }
}

impl Default for CPU {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cpu_data_and_add() {
        let mut cpu = CPU::new();
        // Program:
        //   addr 0: DATA R0 (0x20), addr 1: 5
        //   addr 2: DATA R1 (0x21), addr 3: 3
        //   addr 4: ADD R0, R1 (0x81) → R1 = R0 + R1
        let program = vec![0x20, 0x05, 0x21, 0x03, 0x81];
        cpu.load_program(0, &program);

        // Run 3 instructions × 7 steps
        cpu.run_instructions(3);

        assert_eq!(
            cpu.read_register(R0),
            5,
            "R0 should be 5 from DATA instruction"
        );
        assert_eq!(cpu.read_register(R1), 8, "R1 should be R0 + R1 = 5 + 3 = 8");
    }

    #[test]
    fn test_cpu_store_and_load() {
        let mut cpu = CPU::new();
        // Program:
        //   addr 0: DATA R3 (0x23), addr 1: 42
        //   addr 2: DATA R0 (0x20), addr 3: 100
        //   addr 4: STORE R3 → RAM[R0] (0x13)
        //   addr 5: LOAD R2 ← RAM[R0] (0x02)
        let program = vec![0x23, 42, 0x20, 100, 0x13, 0x02];
        cpu.load_program(0, &program);

        // Run 4 instructions × 7 steps
        cpu.run_instructions(4);

        assert_eq!(cpu.read_register(R3), 42, "R3 should be 42 from DATA");
        assert_eq!(
            cpu.read_ram(100),
            42,
            "RAM[100] should have R3 stored to it"
        );
        assert_eq!(cpu.read_register(R2), 42, "R2 should have loaded RAM[100]");
    }

    #[test]
    fn test_cpu_jump() {
        let mut cpu = CPU::new();
        // Program:
        //   addr 0: DATA R0 (0x20), addr 1: 5
        //   addr 2: JMP 10 (0x40), addr 3: 10
        //   addr 10: DATA R3 (0x23), addr 11: 99
        let mut program = vec![0x20, 5, 0x40, 10];
        program.resize(10, 0); // fill gap
        program.push(0x23); // addr 10: DATA R3
        program.push(99); // addr 11: 99
        cpu.load_program(0, &program);

        // Run: DATA(1) + JMP(1) + DATA(1) = 3 instructions
        cpu.run_instructions(3);

        assert_eq!(cpu.read_register(R0), 5);
        assert_eq!(
            cpu.read_register(R3),
            99,
            "R3 should be 99 after jumping to addr 10"
        );
    }

    #[test]
    fn test_cpu_jump_if_zero() {
        let mut cpu = CPU::new();
        // Program:
        //   addr 0: DATA R0 (0x20), addr 1: 0
        //   addr 2: XOR R0, R0 (0xC0) → result = 0, zero flag set
        //   addr 3: JZ 10 (0x51), addr 4: 10  (jump if zero)
        //   addr 10: DATA R3 (0x23), addr 11: 77
        let mut program = vec![0x20, 0, 0xC0, 0x51, 10];
        program.resize(10, 0);
        program.push(0x23); // addr 10: DATA R3
        program.push(77); // addr 11: 77
        cpu.load_program(0, &program);

        // DATA + XOR + JZ + DATA = 4 instructions
        cpu.run_instructions(4);

        assert_eq!(cpu.read_register(R0), 0);
        assert_eq!(
            cpu.read_register(R3),
            77,
            "should have jumped because zero flag is set"
        );
    }

    #[test]
    fn test_cpu_xor_same_registers() {
        let mut cpu = CPU::new();
        // Program:
        //   addr 0: DATA R2 (0x22), addr 1: 0xFF
        //   addr 2: XOR R2, R2 (0xC2) → R2 = R2 ^ R2 = 0
        let program = vec![0x22, 0xFF, 0xC2];
        cpu.load_program(0, &program);

        cpu.run_instructions(2);

        assert_eq!(cpu.read_register(R2), 0, "R2 XOR R2 should be 0");
        assert!(cpu.read_flags().zero, "zero flag should be set");
    }

    #[test]
    fn test_cpu_add_uses_carry_in() {
        let mut cpu = CPU::new();
        // With an incoming carry, 5 + 0 must produce 6.
        cpu.write_ram(0, 0x81); // ADD R0, R1
        cpu.write_register(R0, 5);
        cpu.write_register(R1, 0);
        cpu.write_flags(Flags {
            carry: true,
            ..Flags::default()
        });
        cpu.run_instructions(1);

        assert_eq!(cpu.read_register(R1), 6);
        assert!(!cpu.read_flags().carry);
    }

    #[test]
    fn test_cpu_clear_flags_clears_equal() {
        let mut cpu = CPU::new();
        let program = vec![
            0x20, 1, // DATA R0, 1
            0x21, 1,    // DATA R1, 1
            0x81, // ADD R0, R1 => equal flag is set
            0x60, // CLR FLAGS
        ];
        cpu.load_program(0, &program);
        cpu.run_instructions(4);

        assert_eq!(cpu.read_flags(), Flags::default());
    }

    #[test]
    fn test_cpu_cmp_and_shift_publish_comparator_flags() {
        let mut cpu = CPU::new();
        let program = vec![
            0x20, 2, // DATA R0, 2
            0x21, 1,    // DATA R1, 1
            0xF1, // CMP R0, R1
        ];
        cpu.load_program(0, &program);
        cpu.run_instructions(3);

        let flags = cpu.read_flags();
        assert!(flags.a_larger);
        assert!(!flags.equal);
        assert!(flags.zero);

        let mut cpu = CPU::new();
        let program = vec![
            0x20, 0x80, // DATA R0, 0x80
            0x21, 0x00, // DATA R1, 0
            0x91, // SHR R0, R1
        ];
        cpu.load_program(0, &program);
        cpu.run_instructions(3);

        assert_eq!(cpu.read_register(R1), 0x40);
        let flags = cpu.read_flags();
        assert!(flags.a_larger);
        assert!(!flags.equal);
    }
}
