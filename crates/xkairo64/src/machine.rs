//! A máquina emulada: busca, decodifica e executa, para o terminal e para a janela.

use crate::cpu::Cpu;
pub use crate::cpu::RETURN_ADDRESS;
use crate::decode::decode;
use crate::error::EmuError;
use crate::interp::{Outcome, execute};
use crate::memory::Memory;

/// Onde o programa é carregado e começa a executar.
pub const LOAD_ADDRESS: u64 = 0x10000;
/// Impede que um laço sem fim trave o emulador.
pub const INSTRUCTION_LIMIT: u64 = 1_000_000;
/// Maior programa aceito, em bytes.
pub const MAX_PROGRAM_SIZE: usize = 16 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Ready,
    Finished,
    Failed(EmuError),
}

/// Uma linha da listagem do programa; `text` é `???` quando a instrução é desconhecida.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListingLine {
    pub address: u64,
    pub bytes: [u8; 4],
    pub text: String,
}

#[derive(Debug)]
pub struct Machine {
    cpu: Cpu,
    memory: Memory,
    status: Status,
    executed: u64,
}

impl Machine {
    pub fn new(program: Vec<u8>) -> Self {
        Self {
            cpu: Cpu::new(LOAD_ADDRESS),
            memory: Memory::new(LOAD_ADDRESS, program),
            status: Status::Ready,
            executed: 0,
        }
    }

    /// Executa uma instrução. Depois do fim ou de um erro, não faz nada.
    pub fn step(&mut self) -> &Status {
        if self.status == Status::Ready {
            self.status = match self.execute_next() {
                Ok(Outcome::Continue) => Status::Ready,
                Ok(Outcome::Return) => Status::Finished,
                Err(error) => Status::Failed(error),
            };
        }
        &self.status
    }

    /// Executa até o fim ou até um erro; o limite de instruções garante que termina.
    pub fn run(&mut self) -> &Status {
        while *self.step() == Status::Ready {}
        &self.status
    }

    pub fn reset(&mut self) {
        self.cpu = Cpu::new(LOAD_ADDRESS);
        self.status = Status::Ready;
        self.executed = 0;
    }

    pub fn cpu(&self) -> &Cpu {
        &self.cpu
    }

    pub fn status(&self) -> &Status {
        &self.status
    }

    /// Quantas instruções o programa tem.
    pub fn instruction_count(&self) -> usize {
        self.memory.len() / 4
    }

    pub fn line(&self, index: usize) -> Option<ListingLine> {
        let offset = u64::try_from(index).ok()?.checked_mul(4)?;
        let address = LOAD_ADDRESS.checked_add(offset)?;
        let bytes = self.memory.fetch(address).ok()?;
        let text = decode(u32::from_le_bytes(bytes))
            .map_or_else(|| "???".to_string(), |instruction| instruction.to_string());
        Some(ListingLine {
            address,
            bytes,
            text,
        })
    }

    fn execute_next(&mut self) -> Result<Outcome, EmuError> {
        let pc = self.cpu.pc;
        if self.executed == INSTRUCTION_LIMIT {
            return Err(EmuError::InstructionLimit {
                limit: INSTRUCTION_LIMIT,
                pc,
            });
        }
        let bytes = self.memory.fetch(pc)?;
        let instruction = decode(u32::from_le_bytes(bytes))
            .ok_or(EmuError::UnknownInstruction { address: pc, bytes })?;
        self.executed += 1;
        Ok(execute(&mut self.cpu, instruction))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn program(words: &[u32]) -> Vec<u8> {
        words.iter().flat_map(|word| word.to_le_bytes()).collect()
    }

    fn machine(words: &[u32]) -> Machine {
        Machine::new(program(words))
    }

    // MOVZ X0, #2 / MOVZ X1, #3 / ADD X0, X0, X1 / RET
    const SUM: [u32; 4] = [0xD280_0040, 0xD280_0061, 0x8B01_0000, 0xD65F_03C0];

    fn failed(error: EmuError) -> Status {
        Status::Failed(error)
    }

    #[test]
    fn runs_sum() {
        let mut machine = machine(&SUM);
        assert_eq!(*machine.run(), Status::Finished);
        assert_eq!(machine.cpu().x(0), 5);
    }

    #[test]
    fn step_advances_one() {
        let mut machine = machine(&SUM);
        assert_eq!(*machine.step(), Status::Ready);
        assert_eq!(machine.cpu().x(0), 2);
        assert_eq!(machine.cpu().pc, 0x10004);
    }

    #[test]
    fn reset_restores() {
        let mut machine = machine(&SUM);
        machine.run();
        machine.reset();
        assert_eq!(*machine.status(), Status::Ready);
        assert_eq!(machine.cpu().x(0), 0);
        assert_eq!(machine.cpu().pc, 0x10000);
    }

    #[test]
    fn unknown_instruction() {
        let mut machine = machine(&[0]);
        let error = EmuError::UnknownInstruction {
            address: 0x10000,
            bytes: [0; 4],
        };
        assert_eq!(*machine.run(), failed(error));
    }

    #[test]
    fn falls_off_end() {
        let mut machine = machine(&SUM[..1]);
        let error = EmuError::PcOutOfBounds { address: 0x10004 };
        assert_eq!(*machine.run(), failed(error));
    }

    #[test]
    fn misaligned_ret() {
        // MOVZ X5, #1 / RET X5
        let mut machine = machine(&[0xD280_0025, 0xD65F_00A0]);
        let error = EmuError::MisalignedPc { address: 1 };
        assert_eq!(*machine.run(), failed(error));
    }

    #[test]
    fn ret_below_base() {
        let mut machine = machine(&[0xD65F_00A0]); // RET X5, com X5 = 0
        let error = EmuError::PcOutOfBounds { address: 0 };
        assert_eq!(*machine.run(), failed(error));
    }

    #[test]
    fn ret_near_top() {
        // MOVZ X1, #4 / SUB X5, XZR, X1 / RET X5
        let mut machine = machine(&[0xD280_0081, 0xCB01_03E5, 0xD65F_00A0]);
        let error = EmuError::PcOutOfBounds {
            address: 0xFFFF_FFFF_FFFF_FFFC,
        };
        assert_eq!(*machine.run(), failed(error));
    }

    #[test]
    fn infinite_loop_stops() {
        let mut machine = machine(&[0x1400_0000]); // B para si mesmo
        let error = EmuError::InstructionLimit {
            limit: INSTRUCTION_LIMIT,
            pc: 0x10000,
        };
        assert_eq!(*machine.run(), failed(error));
    }

    #[test]
    fn limit_is_exact() {
        let mut machine = machine(&[0x1400_0000]);
        for _ in 0..INSTRUCTION_LIMIT {
            machine.step();
        }
        assert_eq!(*machine.status(), Status::Ready);
        assert!(matches!(machine.step(), Status::Failed(_)));
        machine.reset();
        assert_eq!(*machine.step(), Status::Ready);
    }

    #[test]
    fn step_after_end_is_noop() {
        let mut machine = machine(&SUM);
        machine.run();
        let cpu = machine.cpu().clone();
        assert_eq!(*machine.step(), Status::Finished);
        assert_eq!(*machine.cpu(), cpu);
    }

    #[test]
    fn listing_shows_unknown() {
        let machine = machine(&[SUM[0], 0]);
        assert_eq!(machine.instruction_count(), 2);
        let first = ListingLine {
            address: 0x10000,
            bytes: [0x40, 0x00, 0x80, 0xD2],
            text: "MOVZ X0, #2".to_string(),
        };
        assert_eq!(machine.line(0), Some(first));
        assert_eq!(
            machine.line(1).map(|line| line.text),
            Some("???".to_string())
        );
        assert_eq!(machine.line(2), None);
        assert_eq!(machine.line(usize::MAX), None);
    }

    #[test]
    fn error_messages() {
        let unknown = EmuError::UnknownInstruction {
            address: 0x10000,
            bytes: [0, 1, 2, 0xAB],
        };
        assert_eq!(
            unknown.to_string(),
            "unknown instruction at 0x0000000000010000: bytes 00 01 02 ab"
        );
        let limit = EmuError::InstructionLimit {
            limit: INSTRUCTION_LIMIT,
            pc: 0x10000,
        };
        assert_eq!(
            limit.to_string(),
            "instruction limit (1000000) reached at 0x0000000000010000"
        );
    }

    #[test]
    fn call_and_return_from_a_subroutine() {
        let mut machine = machine(&[
            0xAA1E_03F3, /* mov x19, x30 */
            0x9400_0003, /* bl .+12 */
            0x9100_0400, /* add x0, x0, #1 */
            0xD65F_0260, /* ret x19 */
            0xD280_0520, /* movz x0, #41 */
            0xD65F_03C0, /* ret */
        ]);
        assert_eq!(*machine.run(), Status::Finished);
        assert_eq!(machine.cpu().x(0), 42);
    }
}
