//! Contas sobre os registradores.

use crate::cpu::{Cpu, Flags};
use crate::decode::{AluOp, Extend, LogicOp, MoveKind, Operand, SelectKind, ShiftKind, Width};

pub(super) fn move_wide(
    cpu: &mut Cpu,
    kind: MoveKind,
    width: Width,
    rd: u8,
    imm16: u16,
    shift: u8,
) {
    let value = u64::from(imm16) << shift;
    let value = match kind {
        MoveKind::Movz => value,
        MoveKind::Movn => !value,
        // Troca só os 16 bits escolhidos.
        MoveKind::Movk => (cpu.x(rd) & !(0xFFFF << shift)) | value,
    };
    cpu.set_x(rd, width, value);
}

pub(super) fn add_sub(
    cpu: &mut Cpu,
    op: AluOp,
    set_flags: bool,
    width: Width,
    [rd, rn]: [u8; 2],
    operand: Operand,
) {
    // Nas formas com registrador deslocado o 31 é `XZR`; nas outras, `SP`.
    let uses_sp = !matches!(operand, Operand::Shifted { .. });
    let left = if uses_sp { cpu.x_or_sp(rn) } else { cpu.x(rn) };
    let right = value_of(cpu, width, operand);
    // Subtrair é somar o complemento com vai-um: assim `C` e `V` saem da mesma conta.
    let (result, flags) = match op {
        AluOp::Add => add_with_carry(width, left, right, false),
        AluOp::Sub => add_with_carry(width, left, !right, true),
    };
    if set_flags {
        cpu.flags = flags;
    }
    if uses_sp && !set_flags {
        cpu.set_x_or_sp(rd, width, result);
    } else {
        cpu.set_x(rd, width, result);
    }
}

pub(super) fn logical(
    cpu: &mut Cpu,
    op: LogicOp,
    width: Width,
    [rd, rn]: [u8; 2],
    operand: Operand,
) {
    let left = cpu.x(rn);
    let right = value_of(cpu, width, operand);
    let result = match op {
        LogicOp::And | LogicOp::Ands => left & right,
        LogicOp::Orr => left | right,
        LogicOp::Eor => left ^ right,
    } & width.mask();
    if op == LogicOp::Ands {
        cpu.flags = Flags {
            n: negative(width, result),
            z: result == 0,
            c: false,
            v: false,
        };
    }
    match operand {
        Operand::Imm(_) if op != LogicOp::Ands => cpu.set_x_or_sp(rd, width, result),
        _ => cpu.set_x(rd, width, result),
    }
}

/// `SBFM` e `UBFM`: copiam um campo de bits, para baixo ou para cima.
pub(super) fn bitfield(
    cpu: &mut Cpu,
    signed: bool,
    width: Width,
    [rd, rn]: [u8; 2],
    [immr, imms]: [u8; 2],
) {
    let (immr, imms) = (u32::from(immr), u32::from(imms));
    let (len, from, to) = if imms >= immr {
        (imms - immr + 1, immr, 0)
    } else {
        (imms + 1, 0, width.bits() - immr)
    };
    let field = ((cpu.x(rn) & width.mask()) >> from) & (u64::MAX >> (64 - len));
    let mut value = field << to;
    let top = to + len;
    if signed && field >> (len - 1) == 1 && top < 64 {
        value |= u64::MAX << top;
    }
    cpu.set_x(rd, width, value);
}

pub(super) fn pc_relative(cpu: &mut Cpu, page: bool, rd: u8, offset: i64) {
    let base = if page { cpu.pc & !0xFFF } else { cpu.pc };
    cpu.set_x(rd, Width::X, base.wrapping_add_signed(offset));
}

pub(super) fn multiply_add(cpu: &mut Cpu, op: AluOp, width: Width, [rd, rn, rm, ra]: [u8; 4]) {
    let product = cpu.x(rn).wrapping_mul(cpu.x(rm));
    let value = match op {
        AluOp::Add => cpu.x(ra).wrapping_add(product),
        AluOp::Sub => cpu.x(ra).wrapping_sub(product),
    };
    cpu.set_x(rd, width, value);
}

pub(super) fn multiply_high(cpu: &mut Cpu, signed: bool, [rd, rn, rm]: [u8; 3]) {
    let (left, right) = (cpu.x(rn), cpu.x(rm));
    let value = if signed {
        let product = i128::from(left as i64) * i128::from(right as i64);
        (product >> 64) as u64
    } else {
        ((u128::from(left) * u128::from(right)) >> 64) as u64
    };
    cpu.set_x(rd, Width::X, value);
}

/// No ARM64 dividir por zero dá zero, e o menor número dividido por -1 dá ele mesmo.
pub(super) fn divide(cpu: &mut Cpu, signed: bool, width: Width, [rd, rn, rm]: [u8; 3]) {
    let (left, right) = (cpu.x(rn) & width.mask(), cpu.x(rm) & width.mask());
    let quotient = match (signed, width) {
        (false, _) => left.checked_div(right),
        (true, Width::X) => (right != 0).then(|| (left as i64).wrapping_div(right as i64) as u64),
        (true, Width::W) => (right != 0).then(|| (left as i32).wrapping_div(right as i32) as u64),
    };
    let value = quotient.unwrap_or(0);
    cpu.set_x(rd, width, value);
}

fn add_with_carry(width: Width, left: u64, right: u64, carry: bool) -> (u64, Flags) {
    let (left, right) = (left & width.mask(), right & width.mask());
    let sum = u128::from(left) + u128::from(right) + u128::from(carry);
    let result = sum as u64 & width.mask();
    let flags = Flags {
        n: negative(width, result),
        z: result == 0,
        c: sum > u128::from(width.mask()),
        // Estouro com sinal: os operandos têm o mesmo sinal e o resultado, o outro.
        v: negative(width, left) == negative(width, right)
            && negative(width, result) != negative(width, left),
    };
    (result, flags)
}

fn negative(width: Width, value: u64) -> bool {
    value >> (width.bits() - 1) & 1 == 1
}

pub(super) fn select(
    cpu: &mut Cpu,
    kind: SelectKind,
    width: Width,
    holds: bool,
    [rd, rn, rm]: [u8; 3],
) {
    let other = cpu.x(rm);
    let value = if holds {
        cpu.x(rn)
    } else {
        match kind {
            SelectKind::Csel => other,
            SelectKind::Csinc => other.wrapping_add(1),
            SelectKind::Csinv => !other,
            SelectKind::Csneg => other.wrapping_neg(),
        }
    };
    cpu.set_x(rd, width, value);
}

fn value_of(cpu: &Cpu, width: Width, operand: Operand) -> u64 {
    match operand {
        Operand::Imm(value) => value,
        Operand::Shifted { rm, shift, amount } => shifted(cpu.x(rm), width, shift, amount),
        Operand::Extended { rm, extend, amount } => extended(cpu.x(rm), extend) << amount,
    }
}

// Os deslocamentos à direita dependem da largura: em `W`, o sinal é o bit 31.
pub(super) fn shifted(value: u64, width: Width, shift: ShiftKind, amount: u8) -> u64 {
    let amount = u32::from(amount);
    let value = value & width.mask();
    let result = match (shift, width) {
        (ShiftKind::Lsl, _) => value.wrapping_shl(amount),
        (ShiftKind::Lsr, _) => value.wrapping_shr(amount),
        (ShiftKind::Asr, Width::X) => (value as i64).wrapping_shr(amount) as u64,
        (ShiftKind::Asr, Width::W) => (value as u32 as i32).wrapping_shr(amount) as u64,
        (ShiftKind::Ror, Width::X) => value.rotate_right(amount),
        (ShiftKind::Ror, Width::W) => u64::from((value as u32).rotate_right(amount)),
    };
    result & width.mask()
}

pub(super) fn extended(value: u64, extend: Extend) -> u64 {
    match extend {
        Extend::Uxtb => u64::from(value as u8),
        Extend::Uxth => u64::from(value as u16),
        Extend::Uxtw => u64::from(value as u32),
        Extend::Uxtx | Extend::Sxtx => value,
        Extend::Sxtb => i64::from(value as u8 as i8) as u64,
        Extend::Sxth => i64::from(value as u16 as i16) as u64,
        Extend::Sxtw => i64::from(value as u32 as i32) as u64,
    }
}
