//! Por que um Mach-O não pode ser carregado.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MachoError {
    Truncated,
    UnsupportedCpu { cpu_type: u32 },
    Arm64e,
    NotExecutable { file_type: u32 },
    BadCommand,
    DynamicLibrary,
    OldFixups,
    Encrypted,
    UnknownCommand { number: u32 },
    BadSegment,
    Overlap,
    TooManySegments,
    NoEntry,
    BadEntry,
    Bind,
    BadFixups,
    UnsupportedPointerFormat { format: u16 },
}

impl fmt::Display for MachoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match *self {
            MachoError::UnsupportedCpu { cpu_type } => {
                return write!(f, "CPU type 0x{cpu_type:08x} is not supported (only arm64)");
            }
            MachoError::NotExecutable { file_type } => {
                return write!(
                    f,
                    "file type {file_type} is not supported (only executables)"
                );
            }
            MachoError::UnknownCommand { number } => {
                return write!(f, "required load command 0x{number:08x} is not supported");
            }
            MachoError::UnsupportedPointerFormat { format } => {
                return write!(f, "pointer format {format} is not supported (only 2 and 6)");
            }
            MachoError::Bind => "imports from libraries (bind) are not supported yet",
            MachoError::BadFixups => "malformed pointer fixups",
            MachoError::Truncated => "truncated file, or a field points outside it",
            MachoError::Arm64e => "arm64e is not supported (only arm64)",
            MachoError::BadCommand => "malformed load command",
            MachoError::DynamicLibrary => "dynamic libraries are not supported yet",
            MachoError::OldFixups => "the old LC_DYLD_INFO fixups are not supported",
            MachoError::Encrypted => "encrypted programs are not supported",
            MachoError::BadSegment => "invalid segment, or outside 0x100000000..0x110000000",
            MachoError::Overlap => "segments overlap",
            MachoError::TooManySegments => "too many segments",
            MachoError::NoEntry => "no entry point (LC_MAIN)",
            MachoError::BadEntry => "the entry point is outside the code",
        };
        f.write_str(message)
    }
}

impl std::error::Error for MachoError {}
