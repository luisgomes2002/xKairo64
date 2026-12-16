//! Os segmentos: onde cada parte do arquivo fica na memória e o que se pode fazer nela.

use std::ops::Range;

use super::MachoError;
use super::reader::{FileOffset, Reader};
use crate::loader::Segment;

/// Faixa de endereços em que um segmento pode ficar.
pub(super) const IMAGE_BASE: u64 = 0x1_0000_0000;
pub(super) const IMAGE_END: u64 = 0x1_1000_0000;
/// Um executável tem poucos segmentos; o limite mantém a busca na memória barata.
const MAX_SEGMENTS: usize = 16;

const WRITE: u32 = 2;
pub(super) const EXECUTE: u32 = 4;

/// Dado que só é escrito pela correção dos ponteiros (`__DATA_CONST`).
const READ_ONLY_AFTER_FIXUPS: u32 = 0x10;

const HEADER_SIZE: u64 = 72;
const SECTION_SIZE: u64 = 80;

/// Um `LC_SEGMENT_64` como está no arquivo, ainda sem conferir os endereços.
#[derive(Debug)]
pub(super) struct SegmentCommand {
    pub(super) address: u64,
    pub(super) size: u64,
    pub(super) file_offset: FileOffset,
    pub(super) file_size: u64,
    pub(super) protection: u32,
    pub(super) flags: u32,
    /// Endereços da seção `__text`, se houver.
    pub(super) text: Option<Range<u64>>,
}

pub(super) fn parse(command: Reader) -> Result<SegmentCommand, MachoError> {
    let count = u64::from(command.u32_at(64)?);
    // `count` tem 32 bits, então a conta não estoura.
    if HEADER_SIZE + count * SECTION_SIZE > command.len() as u64 {
        return Err(MachoError::BadCommand);
    }
    let mut text = None;
    for index in 0..count {
        let start = HEADER_SIZE + index * SECTION_SIZE;
        if command.slice(FileOffset(start), 16)? != b"__text\0\0\0\0\0\0\0\0\0\0" {
            continue;
        }
        let address = command.u64_at(start + 32)?;
        let size = command.u64_at(start + 40)?;
        let end = address.checked_add(size).ok_or(MachoError::BadSegment)?;
        text = Some(address..end);
    }
    Ok(SegmentCommand {
        address: command.u64_at(24)?,
        size: command.u64_at(32)?,
        file_offset: FileOffset(command.u64_at(40)?),
        file_size: command.u64_at(48)?,
        protection: command.u32_at(60)?,
        flags: command.u32_at(68)?,
        text,
    })
}

/// Confere os segmentos e copia o conteúdo dos que vão para a memória. O `__PAGEZERO`,
/// sem nenhuma permissão, fica de fora: acessá-lo é erro.
pub(super) fn map(file: Reader, commands: &[SegmentCommand]) -> Result<Vec<Segment>, MachoError> {
    let mut segments = Vec::new();
    for command in commands.iter().filter(|command| command.protection != 0) {
        let segment = check(file, command)?;
        if segment.size == 0 {
            continue;
        }
        if segments.len() == MAX_SEGMENTS {
            return Err(MachoError::TooManySegments);
        }
        segments.push(segment);
    }
    segments.sort_by_key(|segment| segment.address);
    // Ordenados, só vizinhos podem se sobrepor. As somas já foram conferidas.
    if segments
        .windows(2)
        .any(|pair| pair[0].address + pair[0].size > pair[1].address)
    {
        return Err(MachoError::Overlap);
    }
    Ok(segments)
}

fn check(file: Reader, command: &SegmentCommand) -> Result<Segment, MachoError> {
    if command.file_size > command.size {
        return Err(MachoError::BadSegment);
    }
    let data = file.slice(command.file_offset, command.file_size)?;
    let end = command.address.checked_add(command.size);
    let end = end.ok_or(MachoError::BadSegment)?;
    if command.address < IMAGE_BASE || end > IMAGE_END {
        return Err(MachoError::BadSegment);
    }
    if let Some(text) = &command.text
        && (text.start < command.address || text.end > end)
    {
        return Err(MachoError::BadSegment);
    }
    Ok(Segment {
        address: command.address,
        size: command.size,
        data: data.to_vec(),
        write: command.protection & WRITE != 0 && command.flags & READ_ONLY_AFTER_FIXUPS == 0,
        execute: command.protection & EXECUTE != 0,
    })
}
