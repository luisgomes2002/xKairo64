//! Decodificador A64: transforma os 32 bits em uma `Instruction`. Não executa nada.

mod branch;
mod data;
mod display;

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
    B {
        offset: i64,
    },
    Ret {
        rn: u8,
    },
}

/// `None` quando a palavra não é uma das instruções suportadas.
pub fn decode(word: u32) -> Option<Instruction> {
    data::decode(word).or_else(|| branch::decode(word))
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
mod tests {
    use super::*;

    fn text(word: u32) -> Option<String> {
        decode(word).map(|instruction| instruction.to_string())
    }

    // As palavras deste módulo foram conferidas com o `aarch64-linux-gnu-as`.
    fn assert_texts(cases: &[(u32, &str)]) {
        for &(word, expected) in cases {
            assert_eq!(text(word).as_deref(), Some(expected), "{word:#010x}");
        }
    }

    #[test]
    fn decodes_known_words() {
        assert_texts(&[
            (0xD280_0040, "MOVZ X0, #2"),
            (0xD280_0061, "MOVZ X1, #3"),
            (0x5280_0020, "MOVZ W0, #1"),
            (0xD2A0_0020, "MOVZ X0, #1, LSL #16"),
            (0x8B01_0000, "ADD X0, X0, X1"),
            (0xCB02_0020, "SUB X0, X1, X2"),
            (0x4B43_1041, "SUB W1, W2, W3, LSR #4"),
            (0x9100_0420, "ADD X0, X1, #1"),
            (0x9140_0420, "ADD X0, X1, #1, LSL #12"),
            (0xD100_43FF, "SUB SP, SP, #16"),
            (0x1400_0002, "B +8"),
            (0x17FF_FFFF, "B -4"),
            (0xD65F_03C0, "RET"),
            (0xD65F_00A0, "RET X5"),
        ]);
    }

    #[test]
    fn decodes_edge_forms() {
        assert_texts(&[
            (0xD2C0_0020, "MOVZ X0, #1, LSL #32"),
            (0xD2E0_0020, "MOVZ X0, #1, LSL #48"),
            (0x113F_FC3F, "ADD WSP, W1, #4095"),
            (0x8B02_FC20, "ADD X0, X1, X2, LSL #63"),
            (0x0B02_7C20, "ADD W0, W1, W2, LSL #31"),
            (0x8B42_0020, "ADD X0, X1, X2, LSR #0"),
            (0x1600_0000, "B -134217728"),
            (0xD65F_03E0, "RET XZR"),
        ]);
    }

    #[test]
    fn rejects_reserved_and_unknown() {
        let words = [
            0x0000_0000,
            0x52C0_0000, // MOVZ W com deslocamento 32 (reservado)
            0x8BC0_0000, // ADD com deslocamento de tipo 3 (reservado)
            0x0B00_8000, // ADD W deslocado em 32 (reservado)
            0xAB01_0000, // ADDS
            0x9400_0000, // BL
            0x8B21_0000, // ADD com registrador estendido
            0xF100_0000, // SUBS imediato
            0xF280_0000, // MOVK
            0x9280_0000, // MOVN
            0xD61F_0000, // BR X0
        ];
        for word in words {
            assert_eq!(decode(word), None, "{word:#010x}");
        }
    }
}
