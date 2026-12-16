//! Erros da emulação.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmuError {
    UnknownInstruction { address: u64, bytes: [u8; 4] },
    PcOutOfBounds { address: u64 },
    MisalignedPc { address: u64 },
    InstructionLimit { limit: u64, pc: u64 },
}

impl fmt::Display for EmuError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            EmuError::UnknownInstruction {
                address,
                bytes: [a, b, c, d],
            } => write!(
                f,
                "unknown instruction at 0x{address:016x}: bytes {a:02x} {b:02x} {c:02x} {d:02x}"
            ),
            EmuError::PcOutOfBounds { address } => {
                write!(f, "PC outside the program: 0x{address:016x}")
            }
            EmuError::MisalignedPc { address } => write!(f, "misaligned PC: 0x{address:016x}"),
            EmuError::InstructionLimit { limit, pc } => {
                write!(f, "instruction limit ({limit}) reached at 0x{pc:016x}")
            }
        }
    }
}

impl std::error::Error for EmuError {}
