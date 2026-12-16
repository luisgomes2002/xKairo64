//! Leituras e escritas na memória.

use super::data::extend_of;
use super::{Access, Address, Instruction, Width, bit, field, register, signed};

pub(super) fn decode(word: u32) -> Option<Instruction> {
    // O bit 26 (vetorial) fica de fora de todas as máscaras, sempre zero.
    if word & 0x3F00_0000 == 0x3900_0000 {
        let offset = i64::from(field(word, 10, 12)) << field(word, 30, 2);
        return single(word, Address::Offset(offset));
    }
    if word & 0x3F00_0000 == 0x3800_0000 {
        return single(word, other_address(word)?);
    }
    if word & 0x3E00_0000 == 0x2800_0000 {
        return pair(word);
    }
    if word & 0x3F00_0000 == 0x1800_0000 {
        return literal(word);
    }
    None
}

/// `LDR` e `LDRSW` de literal: o deslocamento é contado em palavras, a partir do `PC`.
fn literal(word: u32) -> Option<Instruction> {
    let (access, size) = match field(word, 30, 2) {
        0 => (Access::Load, 4),
        1 => (Access::Load, 8),
        2 => (Access::LoadSigned(Width::X), 4),
        // `PRFM`, que não é suportada.
        _ => return None,
    };
    Some(Instruction::LoadLiteral {
        access,
        size,
        rt: register(word, 0),
        offset: signed(field(word, 5, 19), 19) * 4,
    })
}

/// Os modos que dividem a mesma codificação: sem escala, pré, pós e registrador.
fn other_address(word: u32) -> Option<Address> {
    let mode = field(word, 10, 2);
    if bit(word, 21) {
        // O bit 1 de `option` zerado é reservado; os outros modos são atômicos.
        if mode != 2 || !bit(word, 14) {
            return None;
        }
        let scale = if bit(word, 12) { field(word, 30, 2) } else { 0 };
        return Some(Address::Register {
            rm: register(word, 16),
            extend: extend_of(field(word, 13, 3)),
            amount: scale as u8,
        });
    }
    let offset = signed(field(word, 12, 9), 9);
    match mode {
        0 => Some(Address::Unscaled(offset)),
        1 => Some(Address::PostIndex(offset)),
        3 => Some(Address::PreIndex(offset)),
        _ => None,
    }
}

fn writes_back(address: Address) -> bool {
    matches!(address, Address::PreIndex(_) | Address::PostIndex(_))
}

fn single(word: u32, address: Address) -> Option<Instruction> {
    let size_code = field(word, 30, 2);
    let access = match (field(word, 22, 2), size_code) {
        (0, _) => Access::Store,
        (1, _) => Access::Load,
        (2, 0..=2) => Access::LoadSigned(Width::X),
        (3, 0..=1) => Access::LoadSigned(Width::W),
        // `PRFM` e combinações reservadas.
        _ => return None,
    };
    let (rt, rn) = (register(word, 0), register(word, 5));
    // Atualizar a base que também é o dado tem resultado imprevisível.
    if writes_back(address) && rn == rt && rn != 31 {
        return None;
    }
    Some(Instruction::LoadStore {
        access,
        size: 1 << size_code,
        rt,
        rn,
        address,
    })
}

fn pair(word: u32) -> Option<Instruction> {
    let load = bit(word, 22);
    let (size, access) = match (field(word, 30, 2), load) {
        (0, false) => (4, Access::Store),
        (0, true) => (4, Access::Load),
        (1, true) => (4, Access::LoadSigned(Width::X)),
        (2, false) => (8, Access::Store),
        (2, true) => (8, Access::Load),
        _ => return None,
    };
    let offset = signed(field(word, 15, 7), 7) * i64::from(size);
    let address = match field(word, 23, 2) {
        1 => Address::PostIndex(offset),
        2 => Address::Offset(offset),
        3 => Address::PreIndex(offset),
        _ => return None,
    };
    let (rt, rt2, rn) = (register(word, 0), register(word, 10), register(word, 5));
    let base_is_data = writes_back(address) && rn != 31 && (rn == rt || rn == rt2);
    if (load && rt == rt2) || base_is_data {
        return None;
    }
    Some(Instruction::Pair {
        access,
        size,
        rt,
        rt2,
        rn,
        address,
    })
}
