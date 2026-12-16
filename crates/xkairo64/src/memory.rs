//! Memória do programa emulado. Todo acesso é conferido contra os limites.

use crate::error::EmuError;

#[derive(Debug)]
pub struct Memory {
    base: u64,
    bytes: Vec<u8>,
}

impl Memory {
    pub fn new(base: u64, bytes: Vec<u8>) -> Self {
        Self { base, bytes }
    }

    pub fn len(&self) -> usize {
        self.bytes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }

    /// Lê os 4 bytes de uma instrução. O endereço vem do programa emulado: não se confia nele.
    pub fn fetch(&self, address: u64) -> Result<[u8; 4], EmuError> {
        if !address.is_multiple_of(4) {
            return Err(EmuError::MisalignedPc { address });
        }
        self.word(address)
            .ok_or(EmuError::PcOutOfBounds { address })
    }

    // As contas são todas conferidas: um endereço fora da faixa vira `None`, sem estouro.
    fn word(&self, address: u64) -> Option<[u8; 4]> {
        let start = usize::try_from(address.checked_sub(self.base)?).ok()?;
        let end = start.checked_add(4)?;
        self.bytes.get(start..end)?.try_into().ok()
    }
}
