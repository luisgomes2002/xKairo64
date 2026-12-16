use super::*;
use crate::cpu::Cpu;
use crate::decode::decode;
use crate::error::EmuError;
use crate::loader::raw;
use crate::memory::Memory;

/// Roda `word` carregada em `0x10000`, seguida da constante `literal`.
fn load_literal(word: u32, literal: u32) -> (Cpu, Result<Outcome, EmuError>) {
    let program = [word, literal].map(u32::to_le_bytes).concat();
    let mut memory = Memory::new(&raw::load(program).expect("programa válido"));
    let mut cpu = Cpu::new(0x10000);
    let instruction = decode(word).expect("instrução suportada");
    let outcome = execute(&mut cpu, &mut memory, instruction);
    (cpu, outcome)
}

#[test]
fn literal_loads_extend_as_asked() {
    let (cpu, _) = load_literal(0x1800_0020 /* ldr w0, .+4 */, 0x8000_0001);
    assert_eq!((cpu.x(0), cpu.pc), (0x8000_0001, 0x10004));

    let (cpu, _) = load_literal(0x9800_0020 /* ldrsw x0, .+4 */, 0x8000_0001);
    assert_eq!(cpu.x(0), 0xFFFF_FFFF_8000_0001);
}

#[test]
fn literal_outside_the_memory_fails() {
    // Os 8 bytes passam do fim do programa.
    let (cpu, outcome) = load_literal(0x5800_0020 /* ldr x0, .+4 */, 0);
    let error = EmuError::MemoryAccess {
        address: 0x10004,
        size: 8,
        pc: 0x10000,
    };
    assert_eq!(outcome, Err(error));
    assert_eq!((cpu.x(0), cpu.pc), (0, 0x10000));
}
