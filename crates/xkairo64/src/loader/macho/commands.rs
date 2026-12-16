//! A lista de comandos de carga que vem depois do cabeçalho.

use super::MachoError;
use super::header::{self, Header};
use super::reader::{FileOffset, Reader};

pub(super) const SEGMENT_64: u32 = 0x19;
pub(super) const ENCRYPTION_INFO_64: u32 = 0x2C;
pub(super) const MAIN: u32 = 0x8000_0028;
const DYLD_EXPORTS_TRIE: u32 = 0x8000_0033;
const DYLD_CHAINED_FIXUPS: u32 = 0x8000_0034;
const RPATH: u32 = 0x8000_001C;
/// O dyld não pode ignorar um comando com este bit.
const REQUIRED: u32 = 0x8000_0000;

/// Um comando; `body` cobre o comando inteiro, e nada além dele.
pub(super) struct Command<'a> {
    pub(super) number: u32,
    pub(super) body: Reader<'a>,
}

pub(super) fn parse<'a>(file: Reader<'a>, header: &Header) -> Result<Vec<Command<'a>>, MachoError> {
    let mut rest = file.slice(FileOffset(header::SIZE), u64::from(header.commands_size))?;
    let mut commands = Vec::new();
    // Cada volta consome pelo menos 8 bytes, então uma contagem enorme termina em erro.
    for _ in 0..header.command_count {
        let reader = Reader::new(rest);
        let number = reader.u32_at(0).map_err(|_| MachoError::BadCommand)?;
        let size = reader.u32_at(4).map_err(|_| MachoError::BadCommand)? as usize;
        if size < 8 || !size.is_multiple_of(8) || size > rest.len() {
            return Err(MachoError::BadCommand);
        }
        let (command, tail) = rest.split_at(size);
        commands.push(Command {
            number,
            body: Reader::new(command),
        });
        rest = tail;
    }
    Ok(commands)
}

/// Os comandos que não carregam nada: recusa os que o programa não pode dispensar.
pub(super) fn check_other(number: u32) -> Result<(), MachoError> {
    match number {
        // `LC_LOAD_DYLIB` e variações (fraca, reexportada, preguiçosa e para cima).
        0xC | 0x20 | 0x8000_0018 | 0x8000_001F | 0x8000_0023 => Err(MachoError::DynamicLibrary),
        0x22 | 0x8000_0022 => Err(MachoError::OldFixups),
        DYLD_CHAINED_FIXUPS | DYLD_EXPORTS_TRIE | RPATH => Ok(()),
        _ if number & REQUIRED != 0 => Err(MachoError::UnknownCommand { number }),
        _ => Ok(()),
    }
}
