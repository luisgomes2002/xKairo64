//! A listagem do programa, que a janela mostra.

use super::Machine;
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
        let code = &self.image.code;
        (code.end.saturating_sub(code.start) / 4) as usize
    }

    pub fn line(&self, index: usize) -> Option<ListingLine> {
        if index >= self.instruction_count() {
            return None;
        }
        let address = self.code_start() + 4 * index as u64;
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
