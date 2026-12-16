//! Erros da emulação.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmuError {
    UnknownInstruction { address: u64, bytes: [u8; 4] },
    PcOutOfBounds { address: u64 },
    MisalignedPc { address: u64 },
    InstructionLimit { limit: u64, pc: u64 },
    MemoryAccess { address: u64, size: u8, pc: u64 },
    ReadOnlyWrite { address: u64, pc: u64 },
    MisalignedSp { sp: u64, pc: u64 },
    Breakpoint { pc: u64 },
    UnknownSyscall { number: u64, pc: u64 },
    OutputLimit { limit: usize, pc: u64 },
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
            EmuError::MemoryAccess { address, size, pc } => write!(
                f,
                "invalid memory access: {size} bytes at 0x{address:016x} (PC 0x{pc:016x})"
            ),
            EmuError::ReadOnlyWrite { address, pc } => write!(
                f,
                "write to read-only program memory at 0x{address:016x} (PC 0x{pc:016x})"
            ),
            EmuError::Breakpoint { pc } => write!(f, "breakpoint at 0x{pc:016x}"),
            EmuError::UnknownSyscall { number, pc } => {
                write!(f, "unknown system call {number} at 0x{pc:016x}")
            }
            EmuError::OutputLimit { limit, pc } => {
                write!(f, "output limit ({limit} bytes) exceeded at 0x{pc:016x}")
            }
            EmuError::MisalignedSp { sp, pc } => write!(
                f,
                "SP not aligned to 16 bytes: 0x{sp:016x} (PC 0x{pc:016x})"
            ),
        }
    }
}

impl std::error::Error for EmuError {}
