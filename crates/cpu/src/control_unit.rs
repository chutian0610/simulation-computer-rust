//! Gate-level control unit for the 8-bit computer.
//!
//! The instruction register and the stepper are decoded into one-hot lines.
//! Control signals are then formed by AND/OR networks, matching the control
//! section in "But How Do It Know?". `generate_signals` remains as a small
//! compatibility adapter for callers that used the old functional API.

use simulation_computer_circuit::{NOTGate, Wire};
use simulation_computer_components::{
    big_gates::{ANDGateN, ORGateN},
    decoder::DecoderN,
    Component,
};
use simulation_computer_instruction::Instruction;

/// Control signals for a single step of the instruction cycle.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ControlSignals {
    pub enable_iar: bool,
    pub enable_acc: bool,
    pub enable_r0: bool,
    pub enable_r1: bool,
    pub enable_r2: bool,
    pub enable_r3: bool,
    pub enable_ram: bool,
    pub enable_bus1: bool,
    pub set_mar: bool,
    pub set_iar: bool,
    pub set_ir: bool,
    pub set_acc: bool,
    pub set_tmp: bool,
    pub set_r0: bool,
    pub set_r1: bool,
    pub set_r2: bool,
    pub set_r3: bool,
    pub set_ram: bool,
    pub set_flag: bool,
    pub alu_op: [bool; 3],
    pub jump_condition: Option<u8>,
    pub jump_condition_met: bool,
}

/// Gate-level control unit.
#[derive(Debug, Clone)]
pub struct ControlUnit {
    ir: [Wire; 8],
    flags: [Wire; 4],
    step: [Wire; 3],
    step_valid: bool,
    op_decoder: DecoderN,
    reg_a_decoder: DecoderN,
    reg_b_decoder: DecoderN,
    step_decoder: DecoderN,
    signals: ControlSignals,
}

impl ControlUnit {
    pub fn new() -> Self {
        Self {
            ir: [Wire::default(); 8],
            flags: [Wire::default(); 4],
            step: [Wire::default(); 3],
            step_valid: true,
            op_decoder: DecoderN::new(3),
            reg_a_decoder: DecoderN::new(2),
            reg_b_decoder: DecoderN::new(2),
            step_decoder: DecoderN::new(3),
            signals: ControlSignals::default(),
        }
    }

    pub fn set_ir(&mut self, value: u8) {
        let bits: [bool; 8] = std::array::from_fn(|bit| (value >> bit) & 1 != 0);
        self.set_ir_bits(&bits);
    }

    pub fn set_ir_bits(&mut self, bits: &[bool]) {
        assert_eq!(bits.len(), self.ir.len());
        for (wire, value) in self.ir.iter_mut().zip(bits) {
            wire.input(value);
        }
    }

    pub fn set_step(&mut self, step: usize) {
        self.step_valid = (1..=7).contains(&step);
        let encoded = step.saturating_sub(1) as u8;
        for bit in 0..3 {
            self.step[bit].input(&((encoded >> bit) & 1 != 0));
        }
    }

    pub fn set_flags(&mut self, flags: &[bool; 4]) {
        for (wire, value) in self.flags.iter_mut().zip(flags) {
            wire.input(value);
        }
    }

    pub fn signals(&self) -> ControlSignals {
        self.signals.clone()
    }

    pub fn update_state(&mut self) {
        let ir = self.ir.map(|wire| wire.output());
        let step = self.step.map(|wire| wire.output());
        self.op_decoder.input(&ir[4..7].to_vec());
        self.reg_a_decoder.input(&ir[2..4].to_vec());
        self.reg_b_decoder.input(&ir[0..2].to_vec());
        self.step_decoder.input(&step.to_vec());

        let alu_instruction = ir[7];
        let not_alu = gate_not(alu_instruction);
        let op: [bool; 8] = std::array::from_fn(|index| self.op_decoder.get_pin_output(index));
        let type_line: [bool; 8] = std::array::from_fn(|index| gate_and(&[not_alu, op[index]]));
        let alu_line: [bool; 8] =
            std::array::from_fn(|index| gate_and(&[alu_instruction, op[index]]));
        let reg_a: [bool; 4] =
            std::array::from_fn(|index| self.reg_a_decoder.get_pin_output(index));
        let reg_b: [bool; 4] =
            std::array::from_fn(|index| self.reg_b_decoder.get_pin_output(index));
        let mut step_line = [false; 7];
        for index in 0..7 {
            step_line[index] =
                gate_and(&[self.step_valid, self.step_decoder.get_pin_output(index)]);
        }

        let s1 = step_line[0];
        let s2 = step_line[1];
        let s3 = step_line[2];
        let s4 = step_line[3];
        let s5 = step_line[4];
        let s6 = step_line[5];
        let load = type_line[0];
        let store = type_line[1];
        let data = type_line[2];
        let jump_register = type_line[3];
        let jump = type_line[4];
        let jump_if = type_line[5];
        let clear_flags = type_line[6];
        let alu = alu_instruction;
        let not_cmp = gate_not(alu_line[7]);
        let flag_condition = gate_or(&[
            gate_and(&[ir[3], self.flags[0].output()]),
            gate_and(&[ir[2], self.flags[1].output()]),
            gate_and(&[ir[1], self.flags[2].output()]),
            gate_and(&[ir[0], self.flags[3].output()]),
        ]);

        let reg_enable: [bool; 4] = std::array::from_fn(|register| {
            gate_or(&[
                gate_and(&[alu, s4, reg_b[register]]),
                gate_and(&[alu, s5, reg_a[register]]),
                gate_and(&[load, s4, reg_a[register]]),
                gate_and(&[store, s4, reg_a[register]]),
                gate_and(&[store, s5, reg_b[register]]),
                gate_and(&[jump_register, s4, reg_b[register]]),
            ])
        });
        let reg_set: [bool; 4] = std::array::from_fn(|register| {
            gate_or(&[
                gate_and(&[alu, s6, not_cmp, reg_b[register]]),
                gate_and(&[load, s5, reg_b[register]]),
                gate_and(&[data, s5, reg_b[register]]),
            ])
        });

        self.signals = ControlSignals {
            enable_iar: gate_or(&[
                s1,
                gate_and(&[data, s4]),
                gate_and(&[jump_if, s4]),
                gate_and(&[jump, s4]),
            ]),
            enable_acc: gate_or(&[
                s3,
                gate_and(&[data, s6]),
                gate_and(&[jump_if, s5]),
                gate_and(&[alu, s6, not_cmp]),
            ]),
            enable_r0: reg_enable[0],
            enable_r1: reg_enable[1],
            enable_r2: reg_enable[2],
            enable_r3: reg_enable[3],
            enable_ram: gate_or(&[
                s2,
                gate_and(&[load, s5]),
                gate_and(&[data, s5]),
                gate_and(&[jump, s5]),
                gate_and(&[jump_if, s6]),
            ]),
            enable_bus1: gate_or(&[
                s1,
                gate_and(&[data, s4]),
                gate_and(&[jump_if, s4]),
                gate_and(&[clear_flags, s4]),
            ]),
            set_mar: gate_or(&[
                s1,
                gate_and(&[load, s4]),
                gate_and(&[store, s4]),
                gate_and(&[data, s4]),
                gate_and(&[jump, s4]),
                gate_and(&[jump_if, s4]),
            ]),
            set_iar: gate_or(&[
                s3,
                gate_and(&[data, s6]),
                gate_and(&[jump, s5]),
                gate_and(&[jump_if, s5]),
                gate_and(&[jump_if, s6]),
            ]),
            set_ir: s2,
            set_acc: gate_or(&[
                s1,
                gate_and(&[alu, s5]),
                gate_and(&[data, s4]),
                gate_and(&[jump_if, s4]),
            ]),
            set_tmp: gate_and(&[alu, s4]),
            set_r0: reg_set[0],
            set_r1: reg_set[1],
            set_r2: reg_set[2],
            set_r3: reg_set[3],
            set_ram: gate_and(&[store, s5]),
            set_flag: gate_or(&[gate_and(&[alu, s5]), gate_and(&[clear_flags, s4])]),
            alu_op: [
                gate_and(&[
                    alu,
                    s5,
                    gate_or(&[alu_line[1], alu_line[3], alu_line[5], alu_line[7]]),
                ]),
                gate_and(&[
                    alu,
                    s5,
                    gate_or(&[alu_line[2], alu_line[3], alu_line[6], alu_line[7]]),
                ]),
                gate_and(&[
                    alu,
                    s5,
                    gate_or(&[alu_line[4], alu_line[5], alu_line[6], alu_line[7]]),
                ]),
            ],
            jump_condition: if gate_and(&[jump_if, s6]) {
                Some((0..4).fold(0u8, |mask, bit| mask | ((ir[bit] as u8) << bit)))
            } else {
                None
            },
            jump_condition_met: gate_and(&[jump_if, s6, flag_condition]),
        };
    }
}

impl Default for ControlUnit {
    fn default() -> Self {
        Self::new()
    }
}

fn gate_not(input: bool) -> bool {
    let mut gate = NOTGate::default();
    gate.input(&input);
    gate.output()
}

fn gate_and(inputs: &[bool]) -> bool {
    if inputs.is_empty() {
        return false;
    }
    let mut gate = ANDGateN::new(inputs.len());
    gate.input(&inputs.to_vec());
    gate.get_pin_output(0)
}

fn gate_or(inputs: &[bool]) -> bool {
    if inputs.is_empty() {
        return false;
    }
    let mut gate = ORGateN::new(inputs.len());
    gate.input(&inputs.to_vec());
    gate.get_pin_output(0)
}

/// Compatibility adapter for the former functional control-unit API.
pub fn generate_signals(inst: &Instruction, step: usize) -> ControlSignals {
    let mut control = ControlUnit::new();
    control.set_ir(inst.raw);
    control.set_step(step);
    control.update_state();
    control.signals()
}

#[cfg(test)]
mod gate_tests {
    use super::ControlUnit;

    #[test]
    fn gate_control_unit_generates_data_step_five_signals() {
        let mut control = ControlUnit::new();
        control.set_ir(0x23); // DATA R3
        control.set_step(5);
        control.update_state();

        let signals = control.signals();
        assert!(signals.enable_ram);
        assert!(signals.set_r3);
        assert!(!signals.set_r0);
    }

    #[test]
    fn gate_control_unit_generates_alu_operation_from_ir_bits() {
        let mut control = ControlUnit::new();
        control.set_ir(0xE2); // XOR R0, R2
        control.set_step(5);
        control.update_state();

        let signals = control.signals();
        assert_eq!(signals.alu_op, [false, true, true]);
        assert!(signals.enable_r0);
        assert!(signals.set_acc);
        assert!(signals.set_flag);
    }

    #[test]
    fn gate_control_unit_combines_jump_mask_with_flag_register() {
        let mut control = ControlUnit::new();
        control.set_ir(0x58); // jump if carry
        control.set_step(6);
        control.set_flags(&[true, false, false, false]);
        control.update_state();

        assert!(control.signals().jump_condition_met);
    }
}
