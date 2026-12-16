//! Execução das leituras e escritas.

use super::alu::extended;
use crate::cpu::Cpu;
use crate::decode::{Access, Address, Width};
use crate::error::EmuError;
use crate::memory::{AccessFault, Memory};

/// O endereço do acesso e o novo valor da base, se ela mudar.
fn resolve(cpu: &Cpu, rn: u8, address: Address) -> Result<(u64, Option<u64>), EmuError> {
    let base = cpu.x_or_sp(rn);
    if rn == 31 && !base.is_multiple_of(16) {
        return Err(EmuError::MisalignedSp {
            sp: base,
            pc: cpu.pc,
        });
    }
    Ok(match address {
        Address::Offset(offset) | Address::Unscaled(offset) => {
            (base.wrapping_add_signed(offset), None)
        }
        Address::PreIndex(offset) => {
            let target = base.wrapping_add_signed(offset);
            (target, Some(target))
        }
        Address::PostIndex(offset) => (base, Some(base.wrapping_add_signed(offset))),
        Address::Register { rm, extend, amount } => {
            let index = extended(cpu.x(rm), extend) << amount;
            (base.wrapping_add(index), None)
        }
    })
}

fn fault(fault: AccessFault, address: u64, size: usize, pc: u64) -> EmuError {
    match fault {
        AccessFault::Unmapped => EmuError::MemoryAccess {
            address,
            size: size as u8,
            pc,
        },
        AccessFault::ReadOnly => EmuError::ReadOnlyWrite { address, pc },
    }
}

/// Grava na memória ou lê dela e distribui entre os registradores, em um acesso só.
fn transfer(
    cpu: &mut Cpu,
    memory: &mut Memory,
    access: Access,
    size: usize,
    registers: &[u8],
    address: u64,
) -> Result<(), EmuError> {
    // O maior acesso é um par de 8 bytes.
    let mut buffer = [0_u8; 16];
    let total = size * registers.len();
    let pc = cpu.pc;
    if access == Access::Store {
        for (chunk, &rt) in buffer.chunks_mut(size).zip(registers) {
            chunk.copy_from_slice(&cpu.x(rt).to_le_bytes()[..size]);
        }
        return memory
            .write(address, &buffer[..total])
            .map_err(|error| fault(error, address, total, pc));
    }
    memory
        .read(address, &mut buffer[..total])
        .map_err(|error| fault(error, address, total, pc))?;
    for (chunk, &rt) in buffer.chunks(size).zip(registers) {
        let mut bytes = [0_u8; 8];
        bytes[..size].copy_from_slice(chunk);
        let value = u64::from_le_bytes(bytes);
        match access {
            Access::LoadSigned(width) => cpu.set_x(rt, width, sign_extend(value, size)),
            // Sem sinal, o topo já veio zerado.
            _ => cpu.set_x(rt, Width::X, value),
        }
    }
    Ok(())
}

fn sign_extend(value: u64, size: usize) -> u64 {
    let unused = 64 - 8 * size as u32;
    ((value << unused) as i64 >> unused) as u64
}

/// Carga de um endereço relativo à própria instrução.
pub(super) fn load_literal(
    cpu: &mut Cpu,
    memory: &mut Memory,
    access: Access,
    size: u8,
    rt: u8,
    offset: i64,
) -> Result<(), EmuError> {
    let target = cpu.pc.wrapping_add_signed(offset);
    transfer(cpu, memory, access, usize::from(size), &[rt], target)
}

pub(super) fn load_store(
    cpu: &mut Cpu,
    memory: &mut Memory,
    access: Access,
    size: u8,
    registers: &[u8],
    rn: u8,
    address: Address,
) -> Result<(), EmuError> {
    let (target, writeback) = resolve(cpu, rn, address)?;
    transfer(cpu, memory, access, usize::from(size), registers, target)?;
    // A base só muda se o acesso deu certo.
    if let Some(base) = writeback {
        cpu.set_x_or_sp(rn, Width::X, base);
    }
    Ok(())
}
