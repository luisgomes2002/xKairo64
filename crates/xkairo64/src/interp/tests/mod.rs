//! Ajuda comum aos testes do interpretador.

mod alu;
mod branch;
mod memory;
mod system;

use super::*;
use crate::cpu::Cpu;
use crate::decode::decode;
use crate::loader::raw;
use crate::memory::Memory;

fn run(cpu: &mut Cpu, word: u32) -> Option<Outcome> {
    let mut memory = Memory::new(&raw::load(Vec::new()).expect("programa vazio"));
    decode(word).and_then(|instruction| execute(cpu, &mut memory, instruction).ok())
}
