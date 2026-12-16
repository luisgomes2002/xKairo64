//! Interpretador: executa uma `Instruction` sobre a `Cpu`. É a referência para o futuro JIT.

mod alu;
mod memory;

use crate::cpu::{Cpu, RETURN_ADDRESS};
use crate::decode::{Instruction, Width};
use crate::error::EmuError;
use crate::memory::Memory;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Continue,
    /// Um `RET` voltou para quem chamou o programa.
    Return,
    /// O programa pediu um serviço ao sistema; o `PC` já passou do `SVC`.
    Syscall,
}

/// Executa uma instrução e atualiza o `PC`.
pub fn execute(
    cpu: &mut Cpu,
    memory: &mut Memory,
    instruction: Instruction,
) -> Result<Outcome, EmuError> {
    let pc = cpu.pc;
    let mut next = pc.wrapping_add(4);
    let mut outcome = Outcome::Continue;
    match instruction {
        Instruction::MoveWide {
            kind,
            width,
            rd,
            imm16,
            shift,
        } => alu::move_wide(cpu, kind, width, rd, imm16, shift),
        Instruction::AddSub {
            op,
            set_flags,
            width,
            rd,
            rn,
            operand,
        } => alu::add_sub(cpu, op, set_flags, width, [rd, rn], operand),
        Instruction::Logical {
            op,
            width,
            rd,
            rn,
            operand,
        } => alu::logical(cpu, op, width, [rd, rn], operand),
        Instruction::Bitfield {
            signed,
            width,
            rd,
            rn,
            immr,
            imms,
        } => alu::bitfield(cpu, signed, width, [rd, rn], [immr, imms]),
        Instruction::Adr { page, rd, offset } => alu::pc_relative(cpu, page, rd, offset),
        Instruction::Nop => {}
        Instruction::MulAdd {
            op,
            width,
            rd,
            rn,
            rm,
            ra,
        } => alu::multiply_add(cpu, op, width, [rd, rn, rm, ra]),
        Instruction::MulHigh { signed, rd, rn, rm } => {
            alu::multiply_high(cpu, signed, [rd, rn, rm]);
        }
        Instruction::Div {
            signed,
            width,
            rd,
            rn,
            rm,
        } => alu::divide(cpu, signed, width, [rd, rn, rm]),
        Instruction::LoadStore {
            access,
            size,
            rt,
            rn,
            address,
        } => memory::load_store(cpu, memory, access, size, &[rt], rn, address)?,
        Instruction::Pair {
            access,
            size,
            rt,
            rt2,
            rn,
            address,
        } => memory::load_store(cpu, memory, access, size, &[rt, rt2], rn, address)?,
        Instruction::LoadLiteral {
            access,
            size,
            rt,
            offset,
        } => memory::load_literal(cpu, memory, access, size, rt, offset)?,
        Instruction::Svc => outcome = Outcome::Syscall,
        Instruction::Brk { .. } => return Err(EmuError::Breakpoint { pc }),
        Instruction::CondSelect {
            kind,
            width,
            rd,
            rn,
            rm,
            cond,
        } => {
            let holds = cond.holds(cpu.flags);
            alu::select(cpu, kind, width, holds, [rd, rn, rm]);
        }
        Instruction::B { offset } => next = pc.wrapping_add_signed(offset),
        Instruction::BCond { cond, offset } => {
            if cond.holds(cpu.flags) {
                next = pc.wrapping_add_signed(offset);
            }
        }
        Instruction::Cbz {
            nonzero,
            width,
            rt,
            offset,
        } => {
            if (cpu.x(rt) & width.mask() != 0) == nonzero {
                next = pc.wrapping_add_signed(offset);
            }
        }
        Instruction::Tbz {
            nonzero,
            rt,
            bit,
            offset,
        } => {
            if (cpu.x(rt) >> bit & 1 == 1) == nonzero {
                next = pc.wrapping_add_signed(offset);
            }
        }
        Instruction::Bl { offset } => {
            next = pc.wrapping_add_signed(offset);
            cpu.set_x(30, Width::X, pc.wrapping_add(4));
        }
        Instruction::Br { rn } => next = cpu.x(rn),
        Instruction::Blr { rn } => {
            // O destino é lido antes: `rn` pode ser o próprio `X30`.
            next = cpu.x(rn);
            cpu.set_x(30, Width::X, pc.wrapping_add(4));
        }
        Instruction::Ret { rn } => {
            next = cpu.x(rn);
            if next == RETURN_ADDRESS {
                outcome = Outcome::Return;
            }
        }
    }
    cpu.pc = next;
    Ok(outcome)
}

#[cfg(test)]
mod tests;
