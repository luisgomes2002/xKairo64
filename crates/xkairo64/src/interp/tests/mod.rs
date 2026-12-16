//! Ajuda comum aos testes do interpretador.

mod alu;
mod branch;

use super::*;
use crate::cpu::Cpu;
use crate::decode::decode;
use crate::memory::Memory;

fn run(cpu: &mut Cpu, word: u32) -> Option<Outcome> {
    let mut memory = Memory::new(0x10000, Vec::new());
    decode(word).and_then(|instruction| execute(cpu, &mut memory, instruction).ok())
}
