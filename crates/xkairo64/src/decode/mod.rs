//! Decodificador A64: transforma os 32 bits em uma `Instruction`. Não executa nada.

pub mod bitmask;
mod branch;
mod cond;
mod data;
mod display;
mod memory;
mod system;
mod types;

use bitmask::decode_bit_mask;

pub use cond::Cond;
pub use types::{
    Access, Address, AluOp, Extend, Instruction, LogicOp, MoveKind, Operand, SelectKind, ShiftKind,
    Width,
};

/// `None` quando a palavra não é uma das instruções suportadas.
pub fn decode(word: u32) -> Option<Instruction> {
    data::decode(word)
        .or_else(|| branch::decode(word))
        .or_else(|| memory::decode(word))
        .or_else(|| system::decode(word))
}

fn register(word: u32, low_bit: u32) -> u8 {
    field(word, low_bit, 5) as u8
}

/// Os `len` bits da palavra a partir de `low_bit`.
fn field(word: u32, low_bit: u32, len: u32) -> u32 {
    (word >> low_bit) & ((1 << len) - 1)
}

fn bit(word: u32, position: u32) -> bool {
    field(word, position, 1) == 1
}

fn width(word: u32) -> Width {
    if bit(word, 31) { Width::X } else { Width::W }
}

/// Estende o sinal dos `len` bits baixos de `value`.
fn signed(value: u32, len: u32) -> i64 {
    let unused = 64 - len;
    ((u64::from(value) << unused) as i64) >> unused
}

#[cfg(test)]
mod tests;
