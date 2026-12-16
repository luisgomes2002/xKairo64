//! Memória do programa emulado: os segmentos da imagem e a pilha, cada um com a sua
//! permissão. Todo acesso é conferido contra os limites.

mod region;

use region::{Region, find};

use crate::error::EmuError;
use crate::loader::Image;

pub const STACK_SIZE: usize = 1024 * 1024;

/// Por que um acesso a dados não pôde ser feito.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccessFault {
    Unmapped,
    ReadOnly,
}

#[derive(Debug)]
pub struct Memory {
    regions: Vec<Region>,
}

impl Memory {
    /// Mapeia os segmentos da imagem e uma pilha zerada abaixo de `stack_top`.
    pub fn new(image: &Image) -> Self {
        let stack = Region {
            address: image.stack_top.saturating_sub(STACK_SIZE as u64),
            data: vec![0; STACK_SIZE],
            write: true,
            execute: false,
        };
        let segments = image.segments.iter().map(Region::from);
        Self {
            regions: std::iter::once(stack).chain(segments).collect(),
        }
    }

    /// Lê os 4 bytes de uma instrução, de uma região executável.
    pub fn fetch(&self, address: u64) -> Result<[u8; 4], EmuError> {
        if !address.is_multiple_of(4) {
            return Err(EmuError::MisalignedPc { address });
        }
        let outside = EmuError::PcOutOfBounds { address };
        let (index, range) = find(&self.regions, address, 4).ok_or(outside)?;
        let region = &self.regions[index];
        if !region.execute {
            return Err(outside);
        }
        region.data[range].try_into().map_err(|_| outside)
    }

    /// Lê dados. O endereço vem do programa emulado.
    pub fn read(&self, address: u64, out: &mut [u8]) -> Result<(), AccessFault> {
        let (index, range) =
            find(&self.regions, address, out.len()).ok_or(AccessFault::Unmapped)?;
        out.copy_from_slice(&self.regions[index].data[range]);
        Ok(())
    }

    /// Escreve dados. Ou grava tudo, ou não grava nada.
    pub fn write(&mut self, address: u64, data: &[u8]) -> Result<(), AccessFault> {
        let (index, range) =
            find(&self.regions, address, data.len()).ok_or(AccessFault::Unmapped)?;
        let region = &mut self.regions[index];
        if !region.write {
            return Err(AccessFault::ReadOnly);
        }
        region.data[range].copy_from_slice(data);
        Ok(())
    }
}

#[cfg(test)]
mod tests;
