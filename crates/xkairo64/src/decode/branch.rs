//! Desvios.

use super::{Instruction, field, register, signed};

pub(super) fn decode(word: u32) -> Option<Instruction> {
    if word & 0xFC00_0000 == 0x1400_0000 {
        return Some(Instruction::B {
            offset: signed(field(word, 0, 26), 26) * 4,
        });
    }
    if word & 0xFFFF_FC1F == 0xD65F_0000 {
        return Some(Instruction::Ret {
            rn: register(word, 5),
        });
    }
    None
}
