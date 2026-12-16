//! Decodificador A64: transforma os 32 bits em uma `Instruction`. Não executa nada.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Width {
    W,
    X,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShiftKind {
    Lsl,
    Lsr,
    Asr,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AluOp {
    Add,
    Sub,
}

/// O mesmo `enum` é consumido pelo interpretador e, depois, pelo JIT.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Instruction {
    Movz {
        width: Width,
        rd: u8,
        imm16: u16,
        shift: u8,
    },
    AddSubImm {
        op: AluOp,
        width: Width,
        rd: u8,
        rn: u8,
        imm12: u16,
        shift12: bool,
    },
    AddSubReg {
        op: AluOp,
        width: Width,
        rd: u8,
        rn: u8,
        rm: u8,
        shift: ShiftKind,
        amount: u8,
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
    // Cada par máscara/valor isola os bits fixos de uma família (manual da ARM, C4).
    if word & 0x7F80_0000 == 0x5280_0000 {
        return decode_movz(word);
    }
    if word & 0x3F80_0000 == 0x1100_0000 {
        return Some(decode_add_sub_imm(word));
    }
    if word & 0x3F20_0000 == 0x0B00_0000 {
        return decode_add_sub_reg(word);
    }
    if word & 0xFC00_0000 == 0x1400_0000 {
        return Some(decode_branch(word));
    }
    if word & 0xFFFF_FC1F == 0xD65F_0000 {
        return Some(Instruction::Ret {
            rn: register(word, 5),
        });
    }
    None
}

fn register(word: u32, low_bit: u32) -> u8 {
    ((word >> low_bit) & 0x1F) as u8
}

fn width(word: u32) -> Width {
    if word >> 31 == 1 { Width::X } else { Width::W }
}

fn alu_op(word: u32) -> AluOp {
    if word & (1 << 30) == 0 {
        AluOp::Add
    } else {
        AluOp::Sub
    }
}

fn decode_movz(word: u32) -> Option<Instruction> {
    let width = width(word);
    let shift = ((word >> 21) & 0x3) as u8 * 16;
    if width == Width::W && shift >= 32 {
        return None;
    }
    Some(Instruction::Movz {
        width,
        rd: register(word, 0),
        imm16: (word >> 5) as u16,
        shift,
    })
}

fn decode_add_sub_imm(word: u32) -> Instruction {
    Instruction::AddSubImm {
        op: alu_op(word),
        width: width(word),
        rd: register(word, 0),
        rn: register(word, 5),
        imm12: ((word >> 10) & 0xFFF) as u16,
        shift12: word & (1 << 22) != 0,
    }
}

fn decode_add_sub_reg(word: u32) -> Option<Instruction> {
    let width = width(word);
    let shift = match (word >> 22) & 0x3 {
        0 => ShiftKind::Lsl,
        1 => ShiftKind::Lsr,
        2 => ShiftKind::Asr,
        _ => return None,
    };
    let amount = ((word >> 10) & 0x3F) as u8;
    if width == Width::W && amount >= 32 {
        return None;
    }
    Some(Instruction::AddSubReg {
        op: alu_op(word),
        width,
        rd: register(word, 0),
        rn: register(word, 5),
        rm: register(word, 16),
        shift,
        amount,
    })
}

fn decode_branch(word: u32) -> Instruction {
    // Ida e volta no deslocamento para estender o sinal dos 26 bits.
    let imm26 = ((word << 6) as i32) >> 6;
    Instruction::B {
        offset: i64::from(imm26) * 4,
    }
}

/// Registrador 31 é `SP` ou `XZR` conforme a instrução.
#[derive(Clone, Copy)]
enum Reg31 {
    Sp,
    Zero,
}

fn name(width: Width, index: u8, reg31: Reg31) -> String {
    let prefix = match width {
        Width::W => "W",
        Width::X => "X",
    };
    match (index, reg31, width) {
        (31, Reg31::Sp, Width::X) => "SP".to_string(),
        (31, Reg31::Sp, Width::W) => "WSP".to_string(),
        (31, Reg31::Zero, _) => format!("{prefix}ZR"),
        _ => format!("{prefix}{index}"),
    }
}

impl fmt::Display for AluOp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            AluOp::Add => "ADD",
            AluOp::Sub => "SUB",
        })
    }
}

impl fmt::Display for ShiftKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            ShiftKind::Lsl => "LSL",
            ShiftKind::Lsr => "LSR",
            ShiftKind::Asr => "ASR",
        })
    }
}

impl fmt::Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Instruction::Movz {
                width,
                rd,
                imm16,
                shift,
            } => {
                write!(f, "MOVZ {}, #{imm16}", name(width, rd, Reg31::Zero))?;
                if shift != 0 {
                    write!(f, ", LSL #{shift}")?;
                }
                Ok(())
            }
            Instruction::AddSubImm {
                op,
                width,
                rd,
                rn,
                imm12,
                shift12,
            } => {
                let rd = name(width, rd, Reg31::Sp);
                let rn = name(width, rn, Reg31::Sp);
                write!(f, "{op} {rd}, {rn}, #{imm12}")?;
                if shift12 {
                    f.write_str(", LSL #12")?;
                }
                Ok(())
            }
            Instruction::AddSubReg {
                op,
                width,
                rd,
                rn,
                rm,
                shift,
                amount,
            } => {
                let [rd, rn, rm] = [rd, rn, rm].map(|index| name(width, index, Reg31::Zero));
                write!(f, "{op} {rd}, {rn}, {rm}")?;
                if shift != ShiftKind::Lsl || amount != 0 {
                    write!(f, ", {shift} #{amount}")?;
                }
                Ok(())
            }
            Instruction::B { offset } => write!(f, "B {offset:+}"),
            Instruction::Ret { rn: 30 } => f.write_str("RET"),
            Instruction::Ret { rn } => write!(f, "RET {}", name(Width::X, rn, Reg31::Zero)),
        }
    }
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
