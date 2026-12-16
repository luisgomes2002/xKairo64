//! Carregador de Mach-O de 64 bits: executáveis ARM64 sem biblioteca dinâmica.

mod commands;
mod error;
mod fixups;
mod header;
mod reader;
mod segments;

use std::ops::Range;

pub use error::MachoError;

use crate::loader::{Image, ImageKind};
use reader::{FileOffset, Reader};
use segments::{EXECUTE, SegmentCommand};

/// Os primeiros bytes de um Mach-O de 64 bits.
pub const MAGIC: [u8; 4] = [0xCF, 0xFA, 0xED, 0xFE];
/// Endereço logo acima da pilha.
pub const STACK_TOP: u64 = 0x1_7000_0000;

pub fn parse(bytes: &[u8]) -> Result<Image, MachoError> {
    let file = Reader::new(bytes);
    let header = header::parse(file)?;
    let mut segment_commands = Vec::new();
    let mut entry_offset = None;
    let mut fixup_table = None;
    for command in commands::parse(file, &header)? {
        match command.number {
            commands::SEGMENT_64 => segment_commands.push(segments::parse(command.body)?),
            commands::MAIN => entry_offset = Some(command.body.u64_at(8)?),
            commands::ENCRYPTION_INFO_64 if command.body.u32_at(16)? != 0 => {
                return Err(MachoError::Encrypted);
            }
            commands::DYLD_CHAINED_FIXUPS => {
                let start = FileOffset(u64::from(command.body.u32_at(8)?));
                let size = u64::from(command.body.u32_at(12)?);
                fixup_table = Some(file.slice(start, size)?);
            }
            number => commands::check_other(number)?,
        }
    }
    let mut segments = segments::map(file, &segment_commands)?;
    let offset = entry_offset.ok_or(MachoError::NoEntry)?;
    let base = image_base(&segment_commands)?;
    if let Some(table) = fixup_table {
        let addresses: Vec<u64> = segment_commands.iter().map(|s| s.address).collect();
        fixups::apply(&mut segments, &addresses, table, base)?;
    }
    let (entry, code) = entry_point(&segment_commands, base, offset)?;
    Ok(Image {
        kind: ImageKind::MachO,
        segments,
        entry,
        stack_top: STACK_TOP,
        code,
    })
}

/// O endereço do segmento que carrega o começo do arquivo.
fn image_base(segments: &[SegmentCommand]) -> Result<u64, MachoError> {
    segments
        .iter()
        // O `__PAGEZERO` também começa na posição zero, mas não tem nada do arquivo.
        .find(|segment| segment.file_offset.0 == 0 && segment.file_size > 0)
        .map(|segment| segment.address)
        .ok_or(MachoError::BadEntry)
}

/// O endereço de entrada e o trecho de código em que ele está. `LC_MAIN` conta a partir da
/// base da imagem.
fn entry_point(
    segments: &[SegmentCommand],
    base: u64,
    offset: u64,
) -> Result<(u64, Range<u64>), MachoError> {
    let entry = base.checked_add(offset).ok_or(MachoError::BadEntry)?;
    let (segment, end) = segments
        .iter()
        .filter(|segment| segment.protection & EXECUTE != 0)
        .filter_map(|segment| Some((segment, segment.address.checked_add(segment.size)?)))
        .find(|(segment, end)| (segment.address..*end).contains(&entry))
        .ok_or(MachoError::BadEntry)?;
    let code = segment.text.clone().unwrap_or(segment.address..end);
    if !code.contains(&entry) || !entry.is_multiple_of(4) {
        return Err(MachoError::BadEntry);
    }
    Ok((entry, code))
}

#[cfg(test)]
mod tests;
