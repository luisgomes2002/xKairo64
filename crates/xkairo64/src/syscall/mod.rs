//! Chamadas de sistema do iOS: o número vem em `X16` e os argumentos a partir de `X0`.
//! Só existem as que estão aqui.

mod output;
mod write;

pub use output::{Chunk, OUTPUT_LIMIT, Output, Stream};

use crate::cpu::Cpu;
use crate::error::EmuError;
use crate::memory::Memory;

const EXIT: u64 = 1;
const WRITE: u64 = 4;

/// O que a chamada pede à máquina.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Effect {
    Continue,
    Exit(u8),
}

/// Atende a chamada feita pelo `SVC` em `pc`.
pub fn dispatch(
    cpu: &mut Cpu,
    memory: &Memory,
    output: &mut Output,
    pc: u64,
) -> Result<Effect, EmuError> {
    match cpu.x(16) {
        // Só os 8 bits de baixo chegam a quem chamou o programa.
        EXIT => Ok(Effect::Exit(cpu.x(0) as u8)),
        WRITE => write::write(cpu, memory, output, pc).map(|()| Effect::Continue),
        number => Err(EmuError::UnknownSyscall { number, pc }),
    }
}

#[cfg(test)]
mod tests;
