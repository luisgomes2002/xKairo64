//! A máquina emulada: busca, decodifica e executa, para o terminal e para a janela.

mod listing;

use crate::cpu::Cpu;
pub use crate::cpu::RETURN_ADDRESS;
use crate::decode::decode;
use crate::error::EmuError;
use crate::interp::{Outcome, execute};
pub use crate::loader::raw::LOAD_ADDRESS;
use crate::loader::{Image, ImageKind};
use crate::memory::Memory;
use crate::syscall::{Effect, Output, dispatch};
pub use listing::ListingLine;

/// Impede que um laço sem fim trave o emulador.
pub const INSTRUCTION_LIMIT: u64 = 1_000_000;
/// Maior programa aceito, em bytes.
pub const MAX_PROGRAM_SIZE: usize = 16 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Ready,
    /// O programa terminou com este código de saída.
    Finished {
        code: u8,
    },
    Failed(EmuError),
}

/// O estado inicial: começa na entrada do programa, com a pilha vazia.
fn fresh_cpu(image: &Image) -> Cpu {
    let mut cpu = Cpu::new(image.entry);
    cpu.sp = image.stack_top;
    cpu
}

#[derive(Debug)]
pub struct Machine {
    /// Guardada para o **Reset** refazer a memória.
    image: Image,
    cpu: Cpu,
    memory: Memory,
    output: Output,
    status: Status,
    executed: u64,
}

impl Machine {
    pub fn new(image: Image) -> Self {
        Self {
            cpu: fresh_cpu(&image),
            memory: Memory::new(&image),
            output: Output::default(),
            status: Status::Ready,
            executed: 0,
            image,
        }
    }

    pub fn kind(&self) -> ImageKind {
        self.image.kind
    }

    /// Onde começam as instruções, para a listagem.
    pub fn code_start(&self) -> u64 {
        self.image.code.start
    }

    /// Executa uma instrução. Depois do fim ou de um erro, não faz nada.
    pub fn step(&mut self) -> &Status {
        if self.status == Status::Ready {
            self.status = match self.execute_next() {
                Ok(Outcome::Continue) => Status::Ready,
                Ok(Outcome::Return) => Status::Finished {
                    code: self.return_code(),
                },
                Ok(Outcome::Syscall) => self.serve_syscall(),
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
        self.cpu = fresh_cpu(&self.image);
        self.memory = Memory::new(&self.image);
        self.output = Output::default();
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

    /// O que o programa escreveu até agora.
    pub fn output(&self) -> &Output {
        &self.output
    }

    /// Quando o `main` de um Mach-O retorna, `W0` é o código de saída. Um `.bin` não tem
    /// essa convenção: `X0` é o resultado, mostrado na lista de registradores.
    fn return_code(&self) -> u8 {
        match self.image.kind {
            ImageKind::MachO => self.cpu.x(0) as u8,
            ImageKind::Raw => 0,
        }
    }

    fn serve_syscall(&mut self) -> Status {
        // O `PC` já passou do `SVC`.
        let pc = self.cpu.pc.wrapping_sub(4);
        match dispatch(&mut self.cpu, &self.memory, &mut self.output, pc) {
            Ok(Effect::Continue) => Status::Ready,
            Ok(Effect::Exit(code)) => Status::Finished { code },
            Err(error) => Status::Failed(error),
        }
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
mod tests;
