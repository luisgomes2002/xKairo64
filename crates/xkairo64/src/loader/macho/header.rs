//! O cabeçalho: que processador, que tipo de arquivo e quantos comandos.

use super::MachoError;
use super::reader::Reader;

pub(super) const SIZE: u64 = 32;
const CPU_ARM64: u32 = 0x0100_000C;
const SUBTYPE_ARM64E: u32 = 2;
const EXECUTABLE: u32 = 2;

#[derive(Debug)]
pub(super) struct Header {
    pub(super) command_count: u32,
    pub(super) commands_size: u32,
}

pub(super) fn parse(file: Reader) -> Result<Header, MachoError> {
    let cpu_type = file.u32_at(4)?;
    if cpu_type != CPU_ARM64 {
        return Err(MachoError::UnsupportedCpu { cpu_type });
    }
    // O byte de cima do subtipo são marcas.
    match file.u32_at(8)? & 0x00FF_FFFF {
        0 | 1 => {}
        SUBTYPE_ARM64E => return Err(MachoError::Arm64e),
        _ => return Err(MachoError::UnsupportedCpu { cpu_type }),
    }
    let file_type = file.u32_at(12)?;
    if file_type != EXECUTABLE {
        return Err(MachoError::NotExecutable { file_type });
    }
    Ok(Header {
        command_count: file.u32_at(16)?,
        commands_size: file.u32_at(20)?,
    })
}
