//! A listagem do programa, que a janela mostra.

use super::{LOAD_ADDRESS, Machine};
use crate::decode::decode;

/// Uma linha da listagem do programa; `text` é `???` quando a instrução é desconhecida.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListingLine {
    pub address: u64,
    pub bytes: [u8; 4],
    pub text: String,
}

impl Machine {
    /// Quantas instruções o programa tem.
    pub fn instruction_count(&self) -> usize {
        self.memory.len() / 4
    }

    pub fn line(&self, index: usize) -> Option<ListingLine> {
        let offset = u64::try_from(index).ok()?.checked_mul(4)?;
        let address = LOAD_ADDRESS.checked_add(offset)?;
        let bytes = self.memory.fetch(address).ok()?;
        let text = decode(u32::from_le_bytes(bytes))
            .map_or_else(|| "???".to_string(), |instruction| instruction.to_string());
        Some(ListingLine {
            address,
            bytes,
            text,
        })
    }
}
