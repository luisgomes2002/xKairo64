//! As condições de desvios e escolhas, e quando cada uma vale.

use crate::cpu::Flags;

/// Condição de um desvio ou escolha, na ordem da codificação.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cond {
    Eq,
    Ne,
    Cs,
    Cc,
    Mi,
    Pl,
    Vs,
    Vc,
    Hi,
    Ls,
    Ge,
    Lt,
    Gt,
    Le,
    Al,
    Nv,
}

impl Cond {
    pub fn from_code(code: u32) -> Self {
        const ALL: [Cond; 16] = [
            Cond::Eq,
            Cond::Ne,
            Cond::Cs,
            Cond::Cc,
            Cond::Mi,
            Cond::Pl,
            Cond::Vs,
            Cond::Vc,
            Cond::Hi,
            Cond::Ls,
            Cond::Ge,
            Cond::Lt,
            Cond::Gt,
            Cond::Le,
            Cond::Al,
            Cond::Nv,
        ];
        ALL[(code & 0xF) as usize]
    }

    pub fn holds(self, flags: Flags) -> bool {
        let code = self as u8;
        // Os códigos vêm em pares: o ímpar nega o par, menos `NV`, que vale como `AL`.
        let base = match code >> 1 {
            0 => flags.z,
            1 => flags.c,
            2 => flags.n,
            3 => flags.v,
            4 => flags.c && !flags.z,
            5 => flags.n == flags.v,
            6 => flags.n == flags.v && !flags.z,
            _ => true,
        };
        if code & 1 == 1 && self != Cond::Nv {
            !base
        } else {
            base
        }
    }
}
