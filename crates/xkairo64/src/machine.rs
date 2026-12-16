//! A máquina emulada: busca, decodifica e executa, para o terminal e para a janela.

use crate::cpu::Cpu;
pub use crate::cpu::RETURN_ADDRESS;
use crate::decode::decode;
use crate::error::EmuError;
use crate::interp::{Outcome, execute};
use crate::memory::{Memory, STACK_TOP};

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

/// O estado inicial: começa no programa, com a pilha vazia.
fn fresh_cpu() -> Cpu {
    let mut cpu = Cpu::new(LOAD_ADDRESS);
    cpu.sp = STACK_TOP;
    cpu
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
            cpu: fresh_cpu(),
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
        self.cpu = fresh_cpu();
        self.memory.reset_stack();
        self.status = Status::Ready;
        self.executed = 0;
    }

    pub fn cpu(&self) -> &Cpu {
        &self.cpu
    }

    pub fn status(&self) -> &Status {
        &self.status
    }

    /// As 8 palavras de 8 bytes a partir do `SP`; `None` onde não há memória.
    pub fn stack_words(&self) -> [(u64, Option<u64>); 8] {
        std::array::from_fn(|index| {
            let address = self.cpu.sp.wrapping_add(8 * index as u64);
            let mut bytes = [0; 8];
            let read = self.memory.read(address, &mut bytes);
            (address, read.ok().map(|()| u64::from_le_bytes(bytes)))
        })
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
        execute(&mut self.cpu, &mut self.memory, instruction)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::decode::Width;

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

    fn finished(words: &[u32]) -> Machine {
        let mut machine = machine(words);
        assert_eq!(*machine.run(), Status::Finished);
        machine
    }

    fn registers<const N: usize>(machine: &Machine, indexes: [u8; N]) -> [u64; N] {
        indexes.map(|index| machine.cpu().x(index))
    }

    #[test]
    fn signed_and_unsigned_loads() {
        let machine = finished(&[
            0x9280_0000, /* movn x0, #0 */
            0xF81F_0FE0, /* str x0, [sp, #-16]! */
            0x3980_03E1, /* ldrsb x1, [sp] */
            0x39C0_03E2, /* ldrsb w2, [sp] */
            0x7980_03E3, /* ldrsh x3, [sp] */
            0xB980_03E4, /* ldrsw x4, [sp] */
            0x3940_03E5, /* ldrb w5, [sp] */
            0x7940_03E6, /* ldrh w6, [sp] */
            0xB940_03E7, /* ldr w7, [sp] */
            0xF841_07E8, /* ldr x8, [sp], #16 */
            0xD65F_03C0, /* ret */
        ]);
        assert_eq!(
            registers(&machine, [1, 2, 3, 4, 5, 6, 7, 8]),
            [
                u64::MAX,
                0xFFFF_FFFF,
                u64::MAX,
                u64::MAX,
                0xFF,
                0xFFFF,
                0xFFFF_FFFF,
                u64::MAX
            ]
        );
        assert_eq!(machine.cpu().sp, STACK_TOP);
    }

    #[test]
    fn addressing_modes() {
        let machine = finished(&[
            0xD280_00E0, /* movz x0, #7 */
            0xD100_83FF, /* sub sp, sp, #32 */
            0xF900_07E0, /* str x0, [sp, #8] */
            0xF940_07E1, /* ldr x1, [sp, #8] */
            0x9100_03E2, /* add x2, sp, #0 */
            0xF840_8C43, /* ldr x3, [x2, #8]! */
            0xF840_8444, /* ldr x4, [x2], #8 */
            0xD280_0025, /* movz x5, #1 */
            0xF865_7BE6, /* ldr x6, [sp, x5, lsl #3] */
            0xF85F_8047, /* ldur x7, [x2, #-8] */
            0xD65F_03C0, /* ret */
        ]);
        assert_eq!(registers(&machine, [1, 3, 4, 6, 7]), [7; 5]);
        assert_eq!(machine.cpu().x(2), STACK_TOP - 32 + 16);
    }

    #[test]
    fn pairs() {
        let machine = finished(&[
            0xD280_0161, /* movz x1, #11 */
            0x9280_0002, /* movn x2, #0 */
            0xA9BE_0BE1, /* stp x1, x2, [sp, #-32]! */
            0xA8C2_13E3, /* ldp x3, x4, [sp], #32 */
            0x29BE_0BE1, /* stp w1, w2, [sp, #-16]! */
            0x6940_1BE5, /* ldpsw x5, x6, [sp] */
            0x28C2_23E7, /* ldp w7, w8, [sp], #16 */
            0xD65F_03C0, /* ret */
        ]);
        assert_eq!(
            registers(&machine, [3, 4, 5, 6, 7, 8]),
            [11, u64::MAX, 11, u64::MAX, 11, 0xFFFF_FFFF]
        );
        assert_eq!(machine.cpu().sp, STACK_TOP);
    }

    fn error_of(words: &[u32]) -> EmuError {
        match *machine(words).run() {
            Status::Failed(error) => error,
            other => panic!("esperava erro, veio {other:?}"),
        }
    }

    #[test]
    fn failed_access_keeps_the_base() {
        let mut machine = machine(&[0xF840_8420 /* ldr x0, [x1], #8 */]);
        let error = EmuError::MemoryAccess {
            address: 0,
            size: 8,
            pc: 0x10000,
        };
        assert_eq!(*machine.run(), failed(error));
        assert_eq!(machine.cpu().x(1), 0);
        assert_eq!(machine.cpu().pc, 0x10000);
    }

    #[test]
    fn access_errors() {
        let past_the_top = EmuError::MemoryAccess {
            address: STACK_TOP - 8,
            size: 16,
            pc: 0x10000,
        };
        assert_eq!(
            error_of(&[0xA93F_8BE1 /* stp x1, x2, [sp, #-8] */]),
            past_the_top
        );

        let misaligned = EmuError::MisalignedSp {
            sp: STACK_TOP - 8,
            pc: 0x10004,
        };
        assert_eq!(
            error_of(&[
                0xD100_23FF, /* sub sp, sp, #8 */
                0xF900_03E0  /* str x0, [sp] */
            ]),
            misaligned
        );

        let read_only = EmuError::ReadOnlyWrite {
            address: 0x10000,
            pc: 0x10004,
        };
        assert_eq!(
            error_of(&[
                0x1000_0001, /* adr x1, . */
                0xF900_0020  /* str x0, [x1] */
            ]),
            read_only
        );
    }

    #[test]
    fn reads_constants_from_the_program() {
        let machine = finished(&[
            0x1000_0001, /* adr x1, . */
            0xB940_0020, /* ldr w0, [x1] */
            0xD65F_03C0, /* ret */
        ]);
        assert_eq!(
            machine.cpu().x(0),
            u64::from(0x1000_0001_u32 /* adr x1, . */)
        );
    }

    #[test]
    fn reset_clears_the_stack() {
        let mut machine = finished(&[
            0xF85F_03E1, /* ldur x1, [sp, #-16] */
            0xD280_00A0, /* movz x0, #5 */
            0xF81F_03E0, /* stur x0, [sp, #-16] */
            0xD65F_03C0, /* ret */
        ]);
        machine.reset();
        assert_eq!(*machine.run(), Status::Finished);
        assert_eq!(machine.cpu().x(1), 0);
    }

    #[test]
    fn access_error_messages() {
        let access = EmuError::MemoryAccess {
            address: 0,
            size: 8,
            pc: 0x10000,
        };
        assert_eq!(
            access.to_string(),
            "invalid memory access: 8 bytes at 0x0000000000000000 (PC 0x0000000000010000)"
        );
        let write = EmuError::ReadOnlyWrite {
            address: 0x10000,
            pc: 0x10004,
        };
        assert_eq!(
            write.to_string(),
            "write to read-only program memory at 0x0000000000010000 (PC 0x0000000000010004)"
        );
        let sp = EmuError::MisalignedSp { sp: 8, pc: 0x10000 };
        assert_eq!(
            sp.to_string(),
            "SP not aligned to 16 bytes: 0x0000000000000008 (PC 0x0000000000010000)"
        );
    }

    /// Nenhuma palavra, com registradores quaisquer, pode causar pânico.
    #[test]
    fn random_words_never_panic() {
        let mut seed = 0x9E37_79B9_7F4A_7C15_u64;
        let mut random = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        let mut memory = Memory::new(LOAD_ADDRESS, vec![0; 64]);
        for _ in 0..2_000_000 {
            let Some(instruction) = decode(random() as u32) else {
                continue;
            };
            assert!(!instruction.to_string().is_empty());
            let mut cpu = Cpu::new(LOAD_ADDRESS);
            for index in 0..31 {
                // Metade perto das regiões mapeadas, para os acessos também darem certo.
                let value = random();
                let near = [LOAD_ADDRESS, STACK_TOP - 64, 0][value as usize % 3];
                let value = if value & 8 == 0 {
                    value
                } else {
                    near + (value >> 58)
                };
                cpu.set_x(index, Width::X, value);
            }
            cpu.sp = STACK_TOP - (random() & 0x70);
            let _ = execute(&mut cpu, &mut memory, instruction);
        }
    }

    #[test]
    fn stack_words_start_at_the_sp() {
        let mut machine = machine(&[
            0xD280_00A0, /* movz x0, #5 */
            0xF81F_0FE0, /* str x0, [sp, #-16]! */
            0xD65F_03C0, /* ret */
        ]);
        assert!(
            machine
                .stack_words()
                .iter()
                .all(|(_, value)| value.is_none())
        );
        machine.run();
        let words = machine.stack_words();
        assert_eq!(words[0], (STACK_TOP - 16, Some(5)));
        assert_eq!(words[1], (STACK_TOP - 8, Some(0)));
        assert_eq!(words[2], (STACK_TOP, None));
    }
}
