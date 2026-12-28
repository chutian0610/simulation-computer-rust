//! Instruction decoding for the 8-bit computer described in
//! "But How Do It Know?"
//!
//! The book numbers IR bits 0-7 from left (MSB) to right (LSB).
//! This module uses standard bit numbering: bit 7 = MSB, bit 0 = LSB.

/// ALU operation codes (stored in IR bits 6..=4, same position as instruction type).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AluOp {
    Add,
    Shr,
    Shl,
    Not,
    And,
    Or,
    Xor,
    Cmp,
}

impl From<u8> for AluOp {
    fn from(value: u8) -> Self {
        match value {
            0 => Self::Add,
            1 => Self::Shr,
            2 => Self::Shl,
            3 => Self::Not,
            4 => Self::And,
            5 => Self::Or,
            6 => Self::Xor,
            7 => Self::Cmp,
            _ => unreachable!(),
        }
    }
}

/// Instruction types (stored in IR bits 6..=4 when bit 7 = 0).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstructionType {
    Load,
    Store,
    Data,
    JumpRegister,
    Jump,
    JumpIf,
    ClearFlags,
    Io,
}

impl From<u8> for InstructionType {
    fn from(value: u8) -> Self {
        match value {
            0 => Self::Load,
            1 => Self::Store,
            2 => Self::Data,
            3 => Self::JumpRegister,
            4 => Self::Jump,
            5 => Self::JumpIf,
            6 => Self::ClearFlags,
            7 => Self::Io,
            _ => unreachable!(),
        }
    }
}

/// I/O operation types (stored in IR bits 5..=4 for I/O instructions).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IoOp {
    InAddress,
    InData,
    OutAddress,
    OutData,
}

impl From<u8> for IoOp {
    fn from(value: u8) -> Self {
        match value {
            0 => Self::InAddress,
            1 => Self::InData,
            2 => Self::OutAddress,
            3 => Self::OutData,
            _ => unreachable!(),
        }
    }
}

/// A decoded instruction from an 8-bit IR value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Instruction {
    pub raw: u8,
}

impl Instruction {
    pub fn new(raw: u8) -> Self {
        Self { raw }
    }

    /// Book bit 0 (MSB): true when this is an ALU instruction.
    pub fn is_alu(&self) -> bool {
        self.raw & 0x80 != 0
    }

    /// Book bits 1-3: ALU op code (when is_alu) or instruction type (when not).
    fn op_bits(&self) -> u8 {
        (self.raw >> 4) & 0x07
    }

    /// ALU operation (only valid when is_alu is true).
    pub fn alu_op(&self) -> AluOp {
        AluOp::from(self.op_bits())
    }

    /// Instruction type (only valid when is_alu is false).
    pub fn instruction_type(&self) -> InstructionType {
        InstructionType::from(self.op_bits())
    }

    /// Book bits 4-5: Reg A / address register selection.
    pub fn reg_a(&self) -> usize {
        ((self.raw >> 2) & 0x03) as usize
    }

    /// Book bits 6-7: Reg B / data register selection.
    pub fn reg_b(&self) -> usize {
        (self.raw & 0x03) as usize
    }

    /// For JumpIf: flag mask from book bits 4-7.
    /// Bit 3 = Carry, bit 2 = A Larger, bit 1 = Equal, bit 0 = Zero.
    pub fn flag_mask(&self) -> u8 {
        self.raw & 0x0F
    }

    /// For I/O instructions: I/O operation from book bits 4-5.
    pub fn io_op(&self) -> IoOp {
        IoOp::from((self.raw >> 2) & 0x03)
    }

    /// Decode into a structured representation.
    pub fn decode(&self) -> DecodedInstruction {
        if self.is_alu() {
            DecodedInstruction::Alu {
                op: self.alu_op(),
                reg_a: self.reg_a(),
                reg_b: self.reg_b(),
            }
        } else {
            match self.instruction_type() {
                InstructionType::Load => DecodedInstruction::Load {
                    addr_reg: self.reg_a(),
                    dest_reg: self.reg_b(),
                },
                InstructionType::Store => DecodedInstruction::Store {
                    addr_reg: self.reg_a(),
                    src_reg: self.reg_b(),
                },
                InstructionType::Data => DecodedInstruction::Data {
                    dest_reg: self.reg_b(),
                },
                InstructionType::JumpRegister => DecodedInstruction::JumpRegister {
                    addr_reg: self.reg_b(),
                },
                InstructionType::Jump => DecodedInstruction::Jump,
                InstructionType::JumpIf => DecodedInstruction::JumpIf {
                    flag_mask: self.flag_mask(),
                },
                InstructionType::ClearFlags => DecodedInstruction::ClearFlags,
                InstructionType::Io => DecodedInstruction::Io {
                    op: self.io_op(),
                    reg: self.reg_b(),
                    io_address: (self.raw >> 2) & 0x03,
                },
            }
        }
    }
}

/// Structured decoded instruction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodedInstruction {
    Alu {
        op: AluOp,
        reg_a: usize,
        reg_b: usize,
    },
    Load {
        addr_reg: usize,
        dest_reg: usize,
    },
    Store {
        addr_reg: usize,
        src_reg: usize,
    },
    Data {
        dest_reg: usize,
    },
    JumpRegister {
        addr_reg: usize,
    },
    Jump,
    JumpIf {
        flag_mask: u8,
    },
    ClearFlags,
    Io {
        op: IoOp,
        reg: usize,
        io_address: u8,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_alu_instruction() {
        // ADD R2, R3 → 1000 1011
        let inst = Instruction::new(0b1000_1011);
        assert!(inst.is_alu());
        assert_eq!(inst.alu_op(), AluOp::Add);
        assert_eq!(inst.reg_a(), 2);
        assert_eq!(inst.reg_b(), 3);
    }

    #[test]
    fn test_load_instruction() {
        // LOAD R1 ← RAM[R2] → 0000 1010
        let inst = Instruction::new(0b0000_1010);
        assert!(!inst.is_alu());
        assert_eq!(inst.instruction_type(), InstructionType::Load);
        assert_eq!(inst.reg_a(), 2);
        assert_eq!(inst.reg_b(), 2);
    }

    #[test]
    fn test_store_instruction() {
        // STORE R2 → RAM[R1] → 0001 0110
        let inst = Instruction::new(0b0001_0110);
        assert!(!inst.is_alu());
        assert_eq!(inst.instruction_type(), InstructionType::Store);
        assert_eq!(inst.reg_a(), 1);
        assert_eq!(inst.reg_b(), 2);
    }

    #[test]
    fn test_data_instruction() {
        // DATA R3 → 0010 0011
        let inst = Instruction::new(0b0010_0011);
        assert!(!inst.is_alu());
        assert_eq!(inst.instruction_type(), InstructionType::Data);
        assert_eq!(inst.reg_b(), 3);
    }

    #[test]
    fn test_jump_if_instruction() {
        // JC (jump if carry) → 0101 1000
        let inst = Instruction::new(0b0101_1000);
        assert!(!inst.is_alu());
        assert_eq!(inst.instruction_type(), InstructionType::JumpIf);
        assert_eq!(inst.flag_mask(), 0x08); // carry bit
    }

    #[test]
    fn test_instruction_decode() {
        let inst = Instruction::new(0b1000_1011);
        match inst.decode() {
            DecodedInstruction::Alu { op, reg_a, reg_b } => {
                assert_eq!(op, AluOp::Add);
                assert_eq!(reg_a, 2);
                assert_eq!(reg_b, 3);
            }
            _ => panic!("expected ALU instruction"),
        }
    }
}
