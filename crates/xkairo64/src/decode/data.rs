//! Instruções de dados: aritmética e constantes.

use super::{
    AluOp, Cond, Extend, Instruction, LogicOp, MoveKind, Operand, SelectKind, ShiftKind, Width,
    bit, decode_bit_mask, field, register, signed, width,
};

// Cada par máscara/valor isola os bits fixos de uma família (manual da ARM, C4).
pub(super) fn decode(word: u32) -> Option<Instruction> {
    if word == 0xD503_201F {
        return Some(Instruction::Nop);
    }
    if word & 0x1F80_0000 == 0x1280_0000 {
        return move_wide(word);
    }
    if word & 0x1F80_0000 == 0x1200_0000 {
        return logical_imm(word);
    }
    if word & 0x1F20_0000 == 0x0A00_0000 {
        return logical_shifted(word);
    }
    if word & 0x1F80_0000 == 0x1300_0000 {
        return bitfield(word);
    }
    if word & 0x1F00_0000 == 0x1000_0000 {
        return Some(pc_relative(word));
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
    if word & 0x7FE0_0000 == 0x1B00_0000 {
        return Some(multiply_add(word));
    }
    if word & 0xFF60_FC00 == 0x9B40_7C00 {
        return Some(Instruction::MulHigh {
            signed: !bit(word, 23),
            rd: register(word, 0),
            rn: register(word, 5),
            rm: register(word, 16),
        });
    }
    if word & 0x7FE0_F800 == 0x1AC0_0800 {
        return Some(Instruction::Div {
            signed: bit(word, 10),
            width: width(word),
            rd: register(word, 0),
            rn: register(word, 5),
            rm: register(word, 16),
        });
    }
    if word & 0x3FE0_0800 == 0x1A80_0000 {
        return Some(conditional_select(word));
    }
    None
}

fn move_wide(word: u32) -> Option<Instruction> {
    let kind = match field(word, 29, 2) {
        0 => MoveKind::Movn,
        2 => MoveKind::Movz,
        3 => MoveKind::Movk,
        _ => return None,
    };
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
    // `ROR` é reservado na soma e na subtração.
    if field(word, 22, 2) == 3 {
        return None;
    }
    Some(add_sub(word, width, shifted_register(word, width)?))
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

/// O operando "registrador deslocado", comum à aritmética e à lógica.
fn shifted_register(word: u32, width: Width) -> Option<Operand> {
    let shift = match field(word, 22, 2) {
        0 => ShiftKind::Lsl,
        1 => ShiftKind::Lsr,
        2 => ShiftKind::Asr,
        _ => ShiftKind::Ror,
    };
    let amount = field(word, 10, 6);
    if amount >= width.bits() {
        return None;
    }
    Some(Operand::Shifted {
        rm: register(word, 16),
        shift,
        amount: amount as u8,
    })
}

fn logical(word: u32, operand: Operand) -> Instruction {
    let op = match field(word, 29, 2) {
        0 => LogicOp::And,
        1 => LogicOp::Orr,
        2 => LogicOp::Eor,
        _ => LogicOp::Ands,
    };
    Instruction::Logical {
        op,
        width: width(word),
        rd: register(word, 0),
        rn: register(word, 5),
        operand,
    }
}

fn logical_imm(word: u32) -> Option<Instruction> {
    let immr = field(word, 16, 6) as u8;
    let imms = field(word, 10, 6) as u8;
    let mask = decode_bit_mask(bit(word, 22), immr, imms, width(word))?;
    Some(logical(word, Operand::Imm(mask)))
}

fn logical_shifted(word: u32) -> Option<Instruction> {
    Some(logical(word, shifted_register(word, width(word))?))
}

fn bitfield(word: u32) -> Option<Instruction> {
    let signed = match field(word, 29, 2) {
        0 => true,
        2 => false,
        _ => return None,
    };
    let width = width(word);
    let immr = field(word, 16, 6);
    let imms = field(word, 10, 6);
    let wide = width == Width::X;
    if bit(word, 22) != wide || immr >= width.bits() || imms >= width.bits() {
        return None;
    }
    Some(Instruction::Bitfield {
        signed,
        width,
        rd: register(word, 0),
        rn: register(word, 5),
        immr: immr as u8,
        imms: imms as u8,
    })
}

fn pc_relative(word: u32) -> Instruction {
    let page = bit(word, 31);
    let immediate = field(word, 5, 19) << 2 | field(word, 29, 2);
    let offset = signed(immediate, 21);
    Instruction::Adr {
        page,
        rd: register(word, 0),
        offset: if page { offset << 12 } else { offset },
    }
}

fn multiply_add(word: u32) -> Instruction {
    Instruction::MulAdd {
        op: if bit(word, 15) {
            AluOp::Sub
        } else {
            AluOp::Add
        },
        width: width(word),
        rd: register(word, 0),
        rn: register(word, 5),
        rm: register(word, 16),
        ra: register(word, 10),
    }
}
