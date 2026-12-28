//! Control Unit: generates control signals for each step of the instruction cycle.
//!
//! The control unit takes the current IR (Instruction Register) value and the
//! current stepper step number, and produces a set of enable/set signals for
//! all registers, RAM, ALU, and Bus1.

use simulation_computer_instruction::{AluOp, DecodedInstruction, Instruction};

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
}

impl ControlSignals {
    /// Enable a general-purpose register (0-3) onto the bus.
    pub fn set_enable_reg(&mut self, reg: usize) {
        match reg {
            0 => self.enable_r0 = true,
            1 => self.enable_r1 = true,
            2 => self.enable_r2 = true,
            3 => self.enable_r3 = true,
            _ => panic!("invalid register index: {}", reg),
        }
    }

    /// Set a general-purpose register (0-3) from the bus.
    pub fn set_set_reg(&mut self, reg: usize) {
        match reg {
            0 => self.set_r0 = true,
            1 => self.set_r1 = true,
            2 => self.set_r2 = true,
            3 => self.set_r3 = true,
            _ => panic!("invalid register index: {}", reg),
        }
    }

    /// Set the ALU op code from a 3-bit value.
    pub fn set_alu_op(&mut self, op: u8) {
        self.alu_op = [
            op & 0x01 != 0,
            op & 0x02 != 0,
            op & 0x04 != 0,
        ];
    }
}

/// Generate control signals for the given instruction and step.
///
/// Steps 1-3 are the same for all instructions (fetch phase).
/// Steps 4-6 depend on the instruction type (execute phase).
pub fn generate_signals(inst: &Instruction, step: usize) -> ControlSignals {
    let mut signals = ControlSignals::default();

    match step {
        1 => {
            // Fetch: IAR → MAR, IAR + 1 → ACC
            signals.enable_iar = true;
            signals.set_mar = true;
            signals.enable_bus1 = true;
            signals.set_acc = true;
            signals.set_alu_op(0); // ADD
        }
        2 => {
            // Fetch: RAM → IR
            signals.enable_ram = true;
            signals.set_ir = true;
        }
        3 => {
            // Fetch: ACC → IAR
            signals.enable_acc = true;
            signals.set_iar = true;
        }
        _ => execute_phase(&mut signals, inst, step),
    }

    signals
}

fn execute_phase(signals: &mut ControlSignals, inst: &Instruction, step: usize) {
    match inst.decode() {
        DecodedInstruction::Alu { op, reg_a, reg_b } => {
            let op_code = match op {
                AluOp::Add => 0u8,
                AluOp::Shr => 1,
                AluOp::Shl => 2,
                AluOp::Not => 3,
                AluOp::And => 4,
                AluOp::Or => 5,
                AluOp::Xor => 6,
                AluOp::Cmp => 7,
            };
            match step {
                4 => {
                    signals.set_enable_reg(reg_b);
                    signals.set_tmp = true;
                }
                5 => {
                    signals.set_enable_reg(reg_a);
                    signals.set_alu_op(op_code);
                    signals.set_acc = true;
                    signals.set_flag = true;
                }
                6 => {
                    if op_code != 7 {
                        // CMP does not store results back
                        signals.enable_acc = true;
                        signals.set_set_reg(reg_b);
                    }
                }
                _ => {}
            }
        }
        DecodedInstruction::Load { addr_reg, dest_reg } => {
            match step {
                4 => {
                    signals.set_enable_reg(addr_reg);
                    signals.set_mar = true;
                }
                5 => {
                    signals.enable_ram = true;
                    signals.set_set_reg(dest_reg);
                }
                _ => {}
            }
        }
        DecodedInstruction::Store { addr_reg, src_reg } => {
            match step {
                4 => {
                    signals.set_enable_reg(addr_reg);
                    signals.set_mar = true;
                }
                5 => {
                    signals.set_enable_reg(src_reg);
                    signals.set_ram = true;
                }
                _ => {}
            }
        }
        DecodedInstruction::Data { dest_reg } => {
            match step {
                4 => {
                    signals.enable_iar = true;
                    signals.set_mar = true;
                    signals.enable_bus1 = true;
                    signals.set_acc = true;
                    signals.set_alu_op(0); // ADD
                }
                5 => {
                    signals.enable_ram = true;
                    signals.set_set_reg(dest_reg);
                }
                6 => {
                    signals.enable_acc = true;
                    signals.set_iar = true;
                }
                _ => {}
            }
        }
        DecodedInstruction::JumpRegister { addr_reg } => {
            if step == 4 {
                signals.set_enable_reg(addr_reg);
                signals.set_iar = true;
            }
        }
        DecodedInstruction::Jump => {
            match step {
                4 => {
                    signals.enable_iar = true;
                    signals.set_mar = true;
                }
                5 => {
                    signals.enable_ram = true;
                    signals.set_iar = true;
                }
                _ => {}
            }
        }
        DecodedInstruction::JumpIf { flag_mask } => {
            match step {
                4 => {
                    signals.enable_iar = true;
                    signals.set_mar = true;
                    signals.enable_bus1 = true;
                    signals.set_acc = true;
                    signals.set_alu_op(0); // ADD
                }
                5 => {
                    signals.enable_acc = true;
                    signals.set_iar = true;
                }
                6 => {
                    signals.jump_condition = Some(flag_mask);
                    signals.enable_ram = true;
                    signals.set_iar = true;
                }
                _ => {}
            }
        }
        DecodedInstruction::ClearFlags => {
            if step == 4 {
                signals.enable_bus1 = true;
                signals.set_flag = true;
                signals.set_alu_op(0); // ADD
            }
        }
        DecodedInstruction::Io { .. } => {
            // I/O is handled by the CPU's I/O bus, not the main bus
        }
    }
}
