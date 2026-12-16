//! Texto das instruções de dados.

use std::fmt;

use super::{Reg31, name};
use crate::decode::{
    AluOp, Cond, Extend, LogicOp, MoveKind, Operand, SelectKind, ShiftKind, Width,
};

fn shifted(
    f: &mut fmt::Formatter<'_>,
    width: Width,
    rm: u8,
    shift: ShiftKind,
    amount: u8,
) -> fmt::Result {
    f.write_str(&name(width, rm, Reg31::Zero))?;
    if shift != ShiftKind::Lsl || amount != 0 {
        write!(f, ", {shift} #{amount}")?;
    }
    Ok(())
}

pub(super) fn logical(
    f: &mut fmt::Formatter<'_>,
    op: LogicOp,
    width: Width,
    [rd, rn]: [u8; 2],
    operand: Operand,
) -> fmt::Result {
    // Só a forma imediata sem flags escreve no `SP`.
    let destination = match (operand, op) {
        (Operand::Imm(_), LogicOp::And | LogicOp::Orr | LogicOp::Eor) => Reg31::Sp,
        _ => Reg31::Zero,
    };
    let rd = name(width, rd, destination);
    let rn = name(width, rn, Reg31::Zero);
    write!(f, "{op} {rd}, {rn}, ")?;
    match operand {
        Operand::Shifted { rm, shift, amount } => shifted(f, width, rm, shift, amount),
        Operand::Imm(mask) => write!(f, "#{mask:#x}"),
        // O decodificador não gera esta combinação.
        Operand::Extended { .. } => Err(fmt::Error),
    }
}

pub(super) fn add_sub(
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
        Operand::Shifted { rm, shift, amount } => shifted(f, width, rm, shift, amount),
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

pub(super) fn move_wide(
    f: &mut fmt::Formatter<'_>,
    kind: MoveKind,
    width: Width,
    rd: u8,
    imm16: u16,
    shift: u8,
) -> fmt::Result {
    write!(f, "{kind} {}, #{imm16}", name(width, rd, Reg31::Zero))?;
    if shift != 0 {
        write!(f, ", LSL #{shift}")?;
    }
    Ok(())
}

pub(super) fn bitfield(
    f: &mut fmt::Formatter<'_>,
    signed: bool,
    width: Width,
    [rd, rn]: [u8; 2],
    [immr, imms]: [u8; 2],
) -> fmt::Result {
    let op = if signed { "SBFM" } else { "UBFM" };
    let [rd, rn] = [rd, rn].map(|index| name(width, index, Reg31::Zero));
    write!(f, "{op} {rd}, {rn}, #{immr}, #{imms}")
}

pub(super) fn adr(f: &mut fmt::Formatter<'_>, page: bool, rd: u8, offset: i64) -> fmt::Result {
    let op = if page { "ADRP" } else { "ADR" };
    write!(f, "{op} {}, {offset:+}", name(Width::X, rd, Reg31::Zero))
}

pub(super) fn mul_add(
    f: &mut fmt::Formatter<'_>,
    op: AluOp,
    width: Width,
    [rd, rn, rm, ra]: [u8; 4],
) -> fmt::Result {
    let op = match op {
        AluOp::Add => "MADD",
        AluOp::Sub => "MSUB",
    };
    let [rd, rn, rm, ra] = [rd, rn, rm, ra].map(|index| name(width, index, Reg31::Zero));
    write!(f, "{op} {rd}, {rn}, {rm}, {ra}")
}

pub(super) fn mul_high(
    f: &mut fmt::Formatter<'_>,
    signed: bool,
    [rd, rn, rm]: [u8; 3],
) -> fmt::Result {
    let op = if signed { "SMULH" } else { "UMULH" };
    let [rd, rn, rm] = [rd, rn, rm].map(|index| name(Width::X, index, Reg31::Zero));
    write!(f, "{op} {rd}, {rn}, {rm}")
}

pub(super) fn div(
    f: &mut fmt::Formatter<'_>,
    signed: bool,
    width: Width,
    [rd, rn, rm]: [u8; 3],
) -> fmt::Result {
    let op = if signed { "SDIV" } else { "UDIV" };
    let [rd, rn, rm] = [rd, rn, rm].map(|index| name(width, index, Reg31::Zero));
    write!(f, "{op} {rd}, {rn}, {rm}")
}

pub(super) fn cond_select(
    f: &mut fmt::Formatter<'_>,
    kind: SelectKind,
    width: Width,
    [rd, rn, rm]: [u8; 3],
    cond: Cond,
) -> fmt::Result {
    let [rd, rn, rm] = [rd, rn, rm].map(|index| name(width, index, Reg31::Zero));
    write!(f, "{kind} {rd}, {rn}, {rm}, {cond}")
}
