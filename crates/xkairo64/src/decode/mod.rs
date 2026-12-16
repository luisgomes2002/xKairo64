//! Decodificador A64: transforma os 32 bits em uma `Instruction`. Não executa nada.

pub mod bitmask;
mod branch;
mod data;
mod display;
mod memory;

use crate::cpu::Flags;
use bitmask::decode_bit_mask;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Width {
    W,
    X,
}

impl Width {
    pub fn bits(self) -> u32 {
        match self {
            Width::W => 32,
            Width::X => 64,
        }
    }

    /// Os bits que existem nesta largura.
    pub fn mask(self) -> u64 {
        u64::MAX >> (64 - self.bits())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShiftKind {
    Lsl,
    Lsr,
    Asr,
    Ror,
}

/// Como estender um registrador antes de usá-lo: de onde e com qual sinal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Extend {
    Uxtb,
    Uxth,
    Uxtw,
    Uxtx,
    Sxtb,
    Sxth,
    Sxtw,
    Sxtx,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AluOp {
    Add,
    Sub,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogicOp {
    And,
    Orr,
    Eor,
    Ands,
}

/// Como o endereço de um acesso à memória é formado a partir da base `rn`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Address {
    /// Deslocamento de `LDR`/`STR`.
    Offset(i64),
    /// Deslocamento de `LDUR`/`STUR`.
    Unscaled(i64),
    PreIndex(i64),
    PostIndex(i64),
    Register {
        rm: u8,
        extend: Extend,
        amount: u8,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    Load,
    /// Carga que estende o sinal até a largura dada.
    LoadSigned(Width),
    Store,
}

/// O segundo operando de uma instrução de dados.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operand {
    Imm(u64),
    Shifted {
        rm: u8,
        shift: ShiftKind,
        amount: u8,
    },
    Extended {
        rm: u8,
        extend: Extend,
        amount: u8,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveKind {
    Movz,
    Movn,
    Movk,
}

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectKind {
    Csel,
    Csinc,
    Csinv,
    Csneg,
}

/// O mesmo `enum` é consumido pelo interpretador e, depois, pelo JIT.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Instruction {
    MoveWide {
        kind: MoveKind,
        width: Width,
        rd: u8,
        imm16: u16,
        shift: u8,
    },
    AddSub {
        op: AluOp,
        set_flags: bool,
        width: Width,
        rd: u8,
        rn: u8,
        operand: Operand,
    },
    Logical {
        op: LogicOp,
        width: Width,
        rd: u8,
        rn: u8,
        operand: Operand,
    },
    Bitfield {
        signed: bool,
        width: Width,
        rd: u8,
        rn: u8,
        immr: u8,
        imms: u8,
    },
    /// `ADR` e `ADRP`: um endereço relativo ao `PC`.
    Adr {
        page: bool,
        rd: u8,
        offset: i64,
    },
    Nop,
    /// `MADD` e `MSUB`: `ra` mais ou menos o produto.
    MulAdd {
        op: AluOp,
        width: Width,
        rd: u8,
        rn: u8,
        rm: u8,
        ra: u8,
    },
    /// Os 64 bits de cima de um produto de 128.
    MulHigh {
        signed: bool,
        rd: u8,
        rn: u8,
        rm: u8,
    },
    Div {
        signed: bool,
        width: Width,
        rd: u8,
        rn: u8,
        rm: u8,
    },
    /// `size` é 1, 2, 4 ou 8 bytes.
    LoadStore {
        access: Access,
        size: u8,
        rt: u8,
        rn: u8,
        address: Address,
    },
    /// `LDP` e `STP`; `size` é o de cada registrador: 4 ou 8.
    Pair {
        access: Access,
        size: u8,
        rt: u8,
        rt2: u8,
        rn: u8,
        address: Address,
    },
    CondSelect {
        kind: SelectKind,
        width: Width,
        rd: u8,
        rn: u8,
        rm: u8,
        cond: Cond,
    },
    B {
        offset: i64,
    },
    BCond {
        cond: Cond,
        offset: i64,
    },
    Cbz {
        nonzero: bool,
        width: Width,
        rt: u8,
        offset: i64,
    },
    Tbz {
        nonzero: bool,
        rt: u8,
        bit: u8,
        offset: i64,
    },
    Ret {
        rn: u8,
    },
    /// Chamada: guarda o retorno em `X30`.
    Bl {
        offset: i64,
    },
    Br {
        rn: u8,
    },
    Blr {
        rn: u8,
    },
}

/// `None` quando a palavra não é uma das instruções suportadas.
pub fn decode(word: u32) -> Option<Instruction> {
    data::decode(word)
        .or_else(|| branch::decode(word))
        .or_else(|| memory::decode(word))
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
