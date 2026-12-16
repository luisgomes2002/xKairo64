//! Contas sobre os registradores.

use crate::cpu::Cpu;
use crate::decode::{AluOp, Extend, MoveKind, Operand, ShiftKind, Width};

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
    // Em `W` o resultado é truncado na escrita, e os bits de cima dos operandos não o afetam.
    let result = match op {
        AluOp::Add => left.wrapping_add(right),
        AluOp::Sub => left.wrapping_sub(right),
    };
    if uses_sp && !set_flags {
        cpu.set_x_or_sp(rd, width, result);
    } else {
        cpu.set_x(rd, width, result);
    }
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
