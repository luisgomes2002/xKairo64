//! Instruções de dados: aritmética e constantes.

use super::{
    AluOp, Cond, Extend, Instruction, MoveKind, Operand, SelectKind, ShiftKind, Width, bit, field,
    register, width,
};

// Cada par máscara/valor isola os bits fixos de uma família (manual da ARM, C4).
pub(super) fn decode(word: u32) -> Option<Instruction> {
    if word & 0x7F80_0000 == 0x5280_0000 {
        return move_wide(word, MoveKind::Movz);
    }
    if word & 0x1F80_0000 == 0x1100_0000 {
        return Some(add_sub_imm(word));
    }
    if word & 0x1F20_0000 == 0x0B00_0000 {
        return add_sub_shifted(word);
    }
    if word & 0x1FE0_0000 == 0x0B20_0000 {
        return add_sub_extended(word);
    }
    if word & 0x3FE0_0800 == 0x1A80_0000 {
        return Some(conditional_select(word));
    }
    None
}

fn move_wide(word: u32, kind: MoveKind) -> Option<Instruction> {
    let width = width(word);
    let shift = field(word, 21, 2) * 16;
    if shift >= width.bits() {
        return None;
    }
    Some(Instruction::MoveWide {
        kind,
        width,
        rd: register(word, 0),
        imm16: field(word, 5, 16) as u16,
        shift: shift as u8,
    })
}

fn alu_op(word: u32) -> AluOp {
    if bit(word, 30) {
        AluOp::Sub
    } else {
        AluOp::Add
    }
}

fn add_sub(word: u32, width: Width, operand: Operand) -> Instruction {
    Instruction::AddSub {
        op: alu_op(word),
        set_flags: bit(word, 29),
        width,
        rd: register(word, 0),
        rn: register(word, 5),
        operand,
    }
}

fn add_sub_imm(word: u32) -> Instruction {
    let shift = if bit(word, 22) { 12 } else { 0 };
    let value = u64::from(field(word, 10, 12)) << shift;
    add_sub(word, width(word), Operand::Imm(value))
}

fn add_sub_shifted(word: u32) -> Option<Instruction> {
    let width = width(word);
    let shift = match field(word, 22, 2) {
        0 => ShiftKind::Lsl,
        1 => ShiftKind::Lsr,
        2 => ShiftKind::Asr,
        _ => return None,
    };
    let amount = field(word, 10, 6);
    if amount >= width.bits() {
        return None;
    }
    let operand = Operand::Shifted {
        rm: register(word, 16),
        shift,
        amount: amount as u8,
    };
    Some(add_sub(word, width, operand))
}

pub(super) fn extend_of(option: u32) -> Extend {
    match option & 0x7 {
        0 => Extend::Uxtb,
        1 => Extend::Uxth,
        2 => Extend::Uxtw,
        3 => Extend::Uxtx,
        4 => Extend::Sxtb,
        5 => Extend::Sxth,
        6 => Extend::Sxtw,
        _ => Extend::Sxtx,
    }
}

fn add_sub_extended(word: u32) -> Option<Instruction> {
    let amount = field(word, 10, 3);
    if amount > 4 {
        return None;
    }
    let operand = Operand::Extended {
        rm: register(word, 16),
        extend: extend_of(field(word, 13, 3)),
        amount: amount as u8,
    };
    Some(add_sub(word, width(word), operand))
}

fn conditional_select(word: u32) -> Instruction {
    let kind = match (bit(word, 30), bit(word, 10)) {
        (false, false) => SelectKind::Csel,
        (false, true) => SelectKind::Csinc,
        (true, false) => SelectKind::Csinv,
        (true, true) => SelectKind::Csneg,
    };
    Instruction::CondSelect {
        kind,
        width: width(word),
        rd: register(word, 0),
        rn: register(word, 5),
        rm: register(word, 16),
        cond: Cond::from_code(field(word, 12, 4)),
    }
}
