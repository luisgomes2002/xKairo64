//! Desvios.

use super::{Cond, Instruction, bit, field, register, signed, width};

pub(super) fn decode(word: u32) -> Option<Instruction> {
    if word & 0xFC00_0000 == 0x1400_0000 {
        return Some(Instruction::B {
            offset: signed(field(word, 0, 26), 26) * 4,
        });
    }
    if word & 0xFC00_0000 == 0x9400_0000 {
        return Some(Instruction::Bl {
            offset: signed(field(word, 0, 26), 26) * 4,
        });
    }
    if word & 0xFFFF_FC1F == 0xD61F_0000 {
        return Some(Instruction::Br {
            rn: register(word, 5),
        });
    }
    if word & 0xFFFF_FC1F == 0xD63F_0000 {
        return Some(Instruction::Blr {
            rn: register(word, 5),
        });
    }
    if word & 0xFF00_0010 == 0x5400_0000 {
        return Some(Instruction::BCond {
            cond: Cond::from_code(field(word, 0, 4)),
            offset: signed(field(word, 5, 19), 19) * 4,
        });
    }
    if word & 0x7E00_0000 == 0x3400_0000 {
        return Some(Instruction::Cbz {
            nonzero: bit(word, 24),
            width: width(word),
            rt: register(word, 0),
            offset: signed(field(word, 5, 19), 19) * 4,
        });
    }
    if word & 0x7E00_0000 == 0x3600_0000 {
        // O número do bit testado vem partido em dois campos.
        return Some(Instruction::Tbz {
            nonzero: bit(word, 24),
            rt: register(word, 0),
            bit: (field(word, 31, 1) << 5 | field(word, 19, 5)) as u8,
            offset: signed(field(word, 5, 14), 14) * 4,
        });
    }
    if word & 0xFFFF_FC1F == 0xD65F_0000 {
        return Some(Instruction::Ret {
            rn: register(word, 5),
        });
    }
    None
}
