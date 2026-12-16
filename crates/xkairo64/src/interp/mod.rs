//! Interpretador: executa uma `Instruction` sobre a `Cpu`. É a referência para o futuro JIT.

mod alu;

use crate::cpu::{Cpu, RETURN_ADDRESS};
use crate::decode::Instruction;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Continue,
    /// Um `RET` voltou para quem chamou o programa.
    Return,
}

/// Executa uma instrução e atualiza o `PC`.
pub fn execute(cpu: &mut Cpu, instruction: Instruction) -> Outcome {
    let next = cpu.pc.wrapping_add(4);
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
        Instruction::B { offset } => {
            cpu.pc = cpu.pc.wrapping_add_signed(offset);
            return Outcome::Continue;
        }
        Instruction::Ret { rn } => {
            cpu.pc = cpu.x(rn);
            return if cpu.pc == RETURN_ADDRESS {
                Outcome::Return
            } else {
                Outcome::Continue
            };
        }
    }
    cpu.pc = next;
    Outcome::Continue
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cpu::{Cpu, RETURN_ADDRESS};
    use crate::decode::{Width, decode};

    fn run(cpu: &mut Cpu, word: u32) -> Option<Outcome> {
        decode(word).map(|instruction| execute(cpu, instruction))
    }

    #[test]
    fn movz_replaces_register() {
        let mut cpu = Cpu::new(0x10000);
        cpu.set_x(0, Width::X, u64::MAX);
        run(&mut cpu, 0xD2A0_0020); // MOVZ X0, #1, LSL #16
        assert_eq!(cpu.x(0), 0x10000);
        assert_eq!(cpu.pc, 0x10004);
    }

    #[test]
    fn add_w_zeroes_upper() {
        let mut cpu = Cpu::new(0x10000);
        cpu.set_x(0, Width::X, u64::MAX);
        cpu.set_x(1, Width::X, 0xFFFF_FFFF);
        cpu.set_x(2, Width::X, 1);
        run(&mut cpu, 0x0B02_0020); // ADD W0, W1, W2
        assert_eq!(cpu.x(0), 0);
    }

    #[test]
    fn sub_wraps() {
        let mut cpu = Cpu::new(0x10000);
        cpu.set_x(2, Width::X, 1);
        run(&mut cpu, 0xCB02_03E0); // SUB X0, XZR, X2
        assert_eq!(cpu.x(0), u64::MAX);
    }

    #[test]
    fn asr_w_keeps_sign() {
        let mut cpu = Cpu::new(0x10000);
        cpu.set_x(2, Width::X, 0x8000_0000);
        run(&mut cpu, 0x0B82_13E0); // ADD W0, WZR, W2, ASR #4
        assert_eq!(cpu.x(0), 0x0000_0000_F800_0000);
    }

    #[test]
    fn asr_x_keeps_sign() {
        let mut cpu = Cpu::new(0x10000);
        cpu.set_x(2, Width::X, 1 << 63);
        run(&mut cpu, 0x8B82_13E0); // ADD X0, XZR, X2, ASR #4
        assert_eq!(cpu.x(0), 0xF800_0000_0000_0000);
    }

    #[test]
    fn lsr_w_ignores_upper() {
        let mut cpu = Cpu::new(0x10000);
        cpu.set_x(2, Width::X, 0xFFFF_FFFF_0000_0010);
        run(&mut cpu, 0x0B42_13E0); // ADD W0, WZR, W2, LSR #4
        assert_eq!(cpu.x(0), 1);
    }

    #[test]
    fn register_31_is_sp_or_zero() {
        let mut cpu = Cpu::new(0x10000);
        run(&mut cpu, 0xD100_43FF); // SUB SP, SP, #16
        assert_eq!(cpu.sp, 0xFFFF_FFFF_FFFF_FFF0);

        cpu.sp = 7;
        cpu.set_x(0, Width::X, 5);
        run(&mut cpu, 0x8B1F_03E0); // ADD X0, XZR, XZR
        assert_eq!(cpu.x(0), 0);

        run(&mut cpu, 0xD280_003F); // MOVZ XZR, #1
        assert_eq!((cpu.x(31), cpu.sp), (0, 7));
    }

    #[test]
    fn add_immediate_shifted_and_w_sp() {
        let mut cpu = Cpu::new(0x10000);
        cpu.set_x(1, Width::X, 2);
        run(&mut cpu, 0x9140_0420); // ADD X0, X1, #1, LSL #12
        assert_eq!(cpu.x(0), 0x1002);

        cpu.sp = 0xFFFF_FFFF_0000_0000;
        run(&mut cpu, 0x113F_FC3F); // ADD WSP, W1, #4095
        assert_eq!(cpu.sp, 0x1001);
    }

    #[test]
    fn branch_and_ret() {
        let mut cpu = Cpu::new(0x10004);
        run(&mut cpu, 0x17FF_FFFF); // B -4
        assert_eq!(cpu.pc, 0x10000);

        assert_eq!(cpu.x(30), RETURN_ADDRESS);
        assert_eq!(run(&mut cpu, 0xD65F_03C0), Some(Outcome::Return));
        assert_eq!(cpu.pc, RETURN_ADDRESS);

        cpu.set_x(5, Width::X, 0x10008);
        assert_eq!(run(&mut cpu, 0xD65F_00A0), Some(Outcome::Continue)); // RET X5
        assert_eq!(cpu.pc, 0x10008);
    }
}
