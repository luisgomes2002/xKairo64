//! `write(fd, buffer, len)`.

use super::{OUTPUT_LIMIT, Output, Stream};
use crate::cpu::Cpu;
use crate::decode::Width;
use crate::error::EmuError;
use crate::memory::Memory;

/// Números de erro do Darwin.
const EBADF: u64 = 9;
const EFAULT: u64 = 14;

pub(super) fn write(
    cpu: &mut Cpu,
    memory: &Memory,
    output: &mut Output,
    pc: u64,
) -> Result<(), EmuError> {
    // Como no iOS: `C` desligada no sucesso; no erro, `C` ligada e o número em `X0`.
    let (value, failed) = match copy(cpu, memory, output, pc)? {
        Ok(len) => (len, false),
        Err(errno) => (errno, true),
    };
    cpu.set_x(0, Width::X, value);
    cpu.flags.c = failed;
    Ok(())
}

/// Copia o buffer para a saída. O `Err` de dentro é o erro que o programa recebe; o de
/// fora para o emulador.
fn copy(
    cpu: &Cpu,
    memory: &Memory,
    output: &mut Output,
    pc: u64,
) -> Result<Result<u64, u64>, EmuError> {
    // `fd` é um `int`: os 32 bits de cima não contam.
    let stream = match cpu.x(0) as u32 {
        1 => Stream::Out,
        2 => Stream::Err,
        _ => return Ok(Err(EBADF)),
    };
    let len = cpu.x(2);
    if len == 0 {
        return Ok(Ok(0));
    }
    // O tamanho vem do programa: é conferido antes de reservar memória.
    let over_limit = EmuError::OutputLimit {
        limit: OUTPUT_LIMIT,
        pc,
    };
    let size = usize::try_from(len).map_err(|_| over_limit)?;
    if size > output.remaining() {
        return Err(over_limit);
    }
    let mut bytes = vec![0; size];
    if memory.read(cpu.x(1), &mut bytes).is_err() {
        return Ok(Err(EFAULT));
    }
    output.push(stream, bytes);
    Ok(Ok(len))
}
