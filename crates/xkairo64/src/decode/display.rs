//! O texto em assembly de cada instrução.

use std::fmt;

use super::{AluOp, Cond, Extend, Instruction, MoveKind, Operand, SelectKind, ShiftKind, Width};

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
            ShiftKind::Ror => "ROR",
        })
    }
}

impl fmt::Display for Extend {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Extend::Uxtb => "UXTB",
            Extend::Uxth => "UXTH",
            Extend::Uxtw => "UXTW",
            Extend::Uxtx => "UXTX",
            Extend::Sxtb => "SXTB",
            Extend::Sxth => "SXTH",
            Extend::Sxtw => "SXTW",
            Extend::Sxtx => "SXTX",
        })
    }
}

impl fmt::Display for MoveKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            MoveKind::Movz => "MOVZ",
            MoveKind::Movn => "MOVN",
            MoveKind::Movk => "MOVK",
        })
    }
}

impl fmt::Display for Cond {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Cond::Eq => "EQ",
            Cond::Ne => "NE",
            Cond::Cs => "CS",
            Cond::Cc => "CC",
            Cond::Mi => "MI",
            Cond::Pl => "PL",
            Cond::Vs => "VS",
            Cond::Vc => "VC",
            Cond::Hi => "HI",
            Cond::Ls => "LS",
            Cond::Ge => "GE",
            Cond::Lt => "LT",
            Cond::Gt => "GT",
            Cond::Le => "LE",
            Cond::Al => "AL",
            Cond::Nv => "NV",
        })
    }
}

impl fmt::Display for SelectKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            SelectKind::Csel => "CSEL",
            SelectKind::Csinc => "CSINC",
            SelectKind::Csinv => "CSINV",
            SelectKind::Csneg => "CSNEG",
        })
    }
}

fn add_sub(
    f: &mut fmt::Formatter<'_>,
    op: AluOp,
    set_flags: bool,
    width: Width,
    [rd, rn]: [u8; 2],
    operand: Operand,
) -> fmt::Result {
    // Nas formas imediata e estendida o 31 é o `SP`; com flags, o destino é `XZR`.
    let source = match operand {
        Operand::Shifted { .. } => Reg31::Zero,
        _ => Reg31::Sp,
    };
    let destination = if set_flags { Reg31::Zero } else { source };
    let suffix = if set_flags { "S" } else { "" };
    let rd = name(width, rd, destination);
    let rn = name(width, rn, source);
    write!(f, "{op}{suffix} {rd}, {rn}, ")?;
    match operand {
        Operand::Imm(value) if value > 0xFFF => write!(f, "#{}, LSL #12", value >> 12),
        Operand::Imm(value) => write!(f, "#{value}"),
        Operand::Shifted { rm, shift, amount } => {
            f.write_str(&name(width, rm, Reg31::Zero))?;
            if shift != ShiftKind::Lsl || amount != 0 {
                write!(f, ", {shift} #{amount}")?;
            }
            Ok(())
        }
        Operand::Extended { rm, extend, amount } => {
            // O registrador estendido só é `X` quando a extensão parte de 64 bits.
            let source = match extend {
                Extend::Uxtx | Extend::Sxtx => width,
                _ => Width::W,
            };
            write!(f, "{}, {extend}", name(source, rm, Reg31::Zero))?;
            if amount != 0 {
                write!(f, " #{amount}")?;
            }
            Ok(())
        }
    }
}

impl fmt::Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Instruction::MoveWide {
                kind,
                width,
                rd,
                imm16,
                shift,
            } => {
                write!(f, "{kind} {}, #{imm16}", name(width, rd, Reg31::Zero))?;
                if shift != 0 {
                    write!(f, ", LSL #{shift}")?;
                }
                Ok(())
            }
            Instruction::AddSub {
                op,
                set_flags,
                width,
                rd,
                rn,
                operand,
            } => add_sub(f, op, set_flags, width, [rd, rn], operand),
            Instruction::CondSelect {
                kind,
                width,
                rd,
                rn,
                rm,
                cond,
            } => {
                let [rd, rn, rm] = [rd, rn, rm].map(|index| name(width, index, Reg31::Zero));
                write!(f, "{kind} {rd}, {rn}, {rm}, {cond}")
            }
            Instruction::B { offset } => write!(f, "B {offset:+}"),
            Instruction::BCond { cond, offset } => write!(f, "B.{cond} {offset:+}"),
            Instruction::Cbz {
                nonzero,
                width,
                rt,
                offset,
            } => {
                let op = if nonzero { "CBNZ" } else { "CBZ" };
                write!(f, "{op} {}, {offset:+}", name(width, rt, Reg31::Zero))
            }
            Instruction::Tbz {
                nonzero,
                rt,
                bit,
                offset,
            } => {
                let op = if nonzero { "TBNZ" } else { "TBZ" };
                let width = if bit < 32 { Width::W } else { Width::X };
                write!(
                    f,
                    "{op} {}, #{bit}, {offset:+}",
                    name(width, rt, Reg31::Zero)
                )
            }
            Instruction::Ret { rn: 30 } => f.write_str("RET"),
            Instruction::Ret { rn } => write!(f, "RET {}", name(Width::X, rn, Reg31::Zero)),
        }
    }
}
