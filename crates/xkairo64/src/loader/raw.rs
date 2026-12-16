//! Programa sem cabeçalho: os bytes são as próprias instruções.

use super::{FormatError, Image, ImageKind, Segment};

/// Onde o programa é carregado e começa a executar.
pub const LOAD_ADDRESS: u64 = 0x10000;
/// Endereço logo acima da pilha.
pub const STACK_TOP: u64 = 0x8000_0000;

pub fn load(bytes: Vec<u8>) -> Result<Image, FormatError> {
    if !bytes.len().is_multiple_of(4) {
        return Err(FormatError::BadSize { size: bytes.len() });
    }
    let size = bytes.len() as u64;
    Ok(Image {
        kind: ImageKind::Raw,
        segments: vec![Segment {
            address: LOAD_ADDRESS,
            size,
            data: bytes,
            write: false,
            execute: true,
        }],
        entry: LOAD_ADDRESS,
        stack_top: STACK_TOP,
        code: LOAD_ADDRESS..LOAD_ADDRESS + size,
    })
}
