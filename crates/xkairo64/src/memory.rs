//! Memória do programa emulado, em duas regiões: o programa (só leitura) e a pilha.
//! Todo acesso é conferido contra os limites.

use std::ops::Range;

use crate::error::EmuError;

/// Endereço logo acima da pilha; é o valor inicial do `SP`.
pub const STACK_TOP: u64 = 0x8000_0000;
pub const STACK_SIZE: usize = 1024 * 1024;
const STACK_BASE: u64 = STACK_TOP - STACK_SIZE as u64;

/// Por que um acesso a dados não pôde ser feito.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccessFault {
    Unmapped,
    ReadOnly,
}

#[derive(Debug)]
pub struct Memory {
    base: u64,
    program: Vec<u8>,
    stack: Vec<u8>,
}

impl Memory {
    pub fn new(base: u64, program: Vec<u8>) -> Self {
        Self {
            base,
            program,
            stack: vec![0; STACK_SIZE],
        }
    }

    /// Tamanho do programa em bytes.
    pub fn len(&self) -> usize {
        self.program.len()
    }

    pub fn is_empty(&self) -> bool {
        self.program.is_empty()
    }

    pub fn reset_stack(&mut self) {
        self.stack.fill(0);
    }

    /// Lê os 4 bytes de uma instrução. Só o programa é executável.
    pub fn fetch(&self, address: u64) -> Result<[u8; 4], EmuError> {
        if !address.is_multiple_of(4) {
            return Err(EmuError::MisalignedPc { address });
        }
        range(self.base, self.program.len(), address, 4)
            .and_then(|range| self.program[range].try_into().ok())
            .ok_or(EmuError::PcOutOfBounds { address })
    }

    /// Lê dados do programa ou da pilha. O endereço vem do programa emulado.
    pub fn read(&self, address: u64, out: &mut [u8]) -> Result<(), AccessFault> {
        let source = if let Some(range) = range(STACK_BASE, STACK_SIZE, address, out.len()) {
            &self.stack[range]
        } else if let Some(range) = range(self.base, self.program.len(), address, out.len()) {
            &self.program[range]
        } else {
            return Err(AccessFault::Unmapped);
        };
        out.copy_from_slice(source);
        Ok(())
    }

    /// Escreve na pilha. Ou grava tudo, ou não grava nada.
    pub fn write(&mut self, address: u64, data: &[u8]) -> Result<(), AccessFault> {
        if let Some(range) = range(STACK_BASE, STACK_SIZE, address, data.len()) {
            self.stack[range].copy_from_slice(data);
            return Ok(());
        }
        if range(self.base, self.program.len(), address, data.len()).is_some() {
            return Err(AccessFault::ReadOnly);
        }
        Err(AccessFault::Unmapped)
    }
}

// Os índices de um acesso que cabe inteiro na região. As contas são conferidas: um
// endereço qualquer vira `None`, sem estouro.
fn range(base: u64, region_len: usize, address: u64, len: usize) -> Option<Range<usize>> {
    let start = usize::try_from(address.checked_sub(base)?).ok()?;
    let end = start.checked_add(len)?;
    (end <= region_len).then_some(start..end)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn memory() -> Memory {
        Memory::new(0x10000, vec![1, 2, 3, 4, 5, 6, 7, 8])
    }

    #[test]
    fn stack_keeps_what_was_written() {
        let mut memory = memory();
        for size in [1, 2, 4, 8] {
            // Endereço não alinhado de propósito.
            let address = STACK_TOP - 27;
            let data = [0xAB; 8];
            assert_eq!(memory.write(address, &data[..size]), Ok(()));
            let mut out = [0; 8];
            assert_eq!(memory.read(address, &mut out[..size]), Ok(()));
            assert_eq!(out[..size], data[..size]);
        }
    }

    #[test]
    fn rejects_accesses_outside_the_regions() {
        let mut memory = memory();
        let bottom = STACK_TOP - STACK_SIZE as u64;
        for address in [0, u64::MAX - 3, STACK_TOP - 4, bottom - 1, 0x10004] {
            let mut out = [0; 8];
            assert_eq!(memory.read(address, &mut out), Err(AccessFault::Unmapped));
            assert_eq!(memory.write(address, &out), Err(AccessFault::Unmapped));
        }
    }

    #[test]
    fn program_is_read_only() {
        let mut memory = memory();
        assert_eq!(memory.write(0x10000, &[0]), Err(AccessFault::ReadOnly));
        let mut out = [0; 2];
        assert_eq!(memory.read(0x10001, &mut out), Ok(()));
        assert_eq!(out, [2, 3]);
    }

    #[test]
    fn partial_write_changes_nothing() {
        let mut memory = memory();
        assert!(memory.write(STACK_TOP - 4, &[9; 8]).is_err());
        let mut out = [0; 4];
        assert_eq!(memory.read(STACK_TOP - 4, &mut out), Ok(()));
        assert_eq!(out, [0; 4]);
    }
}
