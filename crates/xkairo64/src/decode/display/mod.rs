//! O texto em assembly de cada instrução, com um módulo por área.

mod branch;
mod data;
mod memory;

use std::fmt;

use super::{AluOp, Cond, Extend, Instruction, LogicOp, MoveKind, SelectKind, ShiftKind, Width};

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

impl fmt::Display for LogicOp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            LogicOp::And => "AND",
            LogicOp::Orr => "ORR",
            LogicOp::Eor => "EOR",
            LogicOp::Ands => "ANDS",
        })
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
            } => data::move_wide(f, kind, width, rd, imm16, shift),
            Instruction::AddSub {
                op,
                set_flags,
                width,
                rd,
                rn,
                operand,
            } => data::add_sub(f, op, set_flags, width, [rd, rn], operand),
            Instruction::Logical {
                op,
                width,
                rd,
                rn,
                operand,
            } => data::logical(f, op, width, [rd, rn], operand),
            Instruction::Bitfield {
                signed,
                width,
                rd,
                rn,
                immr,
                imms,
            } => data::bitfield(f, signed, width, [rd, rn], [immr, imms]),
            Instruction::Adr { page, rd, offset } => data::adr(f, page, rd, offset),
            Instruction::Nop => f.write_str("NOP"),
            Instruction::MulAdd {
                op,
                width,
                rd,
                rn,
                rm,
                ra,
            } => data::mul_add(f, op, width, [rd, rn, rm, ra]),
            Instruction::MulHigh { signed, rd, rn, rm } => data::mul_high(f, signed, [rd, rn, rm]),
            Instruction::Div {
                signed,
                width,
                rd,
                rn,
                rm,
            } => data::div(f, signed, width, [rd, rn, rm]),
            Instruction::LoadStore {
                access,
                size,
                rt,
                rn,
                address,
            } => memory::load_store(f, access, size, [rt, rn], address),
            Instruction::Pair {
                access,
                size,
                rt,
                rt2,
                rn,
                address,
            } => memory::pair(f, access, size, [rt, rt2, rn], address),
            Instruction::CondSelect {
                kind,
                width,
                rd,
                rn,
                rm,
                cond,
            } => data::cond_select(f, kind, width, [rd, rn, rm], cond),
            Instruction::B { offset } => write!(f, "B {offset:+}"),
            Instruction::BCond { cond, offset } => branch::b_cond(f, cond, offset),
            Instruction::Cbz {
                nonzero,
                width,
                rt,
                offset,
            } => branch::cbz(f, nonzero, width, rt, offset),
            Instruction::Tbz {
                nonzero,
                rt,
                bit,
                offset,
            } => branch::tbz(f, nonzero, rt, bit, offset),
            Instruction::Svc => f.write_str("SVC #128"),
            Instruction::Brk { imm } => write!(f, "BRK #{imm}"),
            Instruction::LoadLiteral {
                access,
                rt,
                offset,
                size,
            } => memory::load_literal(f, access, size, rt, offset),
            Instruction::Bl { offset } => write!(f, "BL {offset:+}"),
            Instruction::Br { rn } => branch::register(f, "BR", rn),
            Instruction::Blr { rn } => branch::register(f, "BLR", rn),
            Instruction::Ret { rn: 30 } => f.write_str("RET"),
            Instruction::Ret { rn } => branch::register(f, "RET", rn),
        }
    }
}
