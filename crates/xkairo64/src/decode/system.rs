//! Instruções de sistema: chamada ao sistema e ponto de parada.

use super::{Instruction, field};

const SVC: u32 = 0xD400_0001;
const BRK: u32 = 0xD420_0000;
/// O imediato que o iOS usa nas chamadas de sistema.
const SYSCALL_IMM: u32 = 0x80;

pub(super) fn decode(word: u32) -> Option<Instruction> {
    let imm = field(word, 5, 16);
    // O que sobra sem o imediato diz qual é a instrução.
    match word & 0xFFE0_001F {
        SVC if imm == SYSCALL_IMM => Some(Instruction::Svc),
        BRK => Some(Instruction::Brk { imm: imm as u16 }),
        _ => None,
    }
}
