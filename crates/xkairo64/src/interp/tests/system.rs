use super::*;
use crate::cpu::Cpu;
use crate::decode::decode;
use crate::error::EmuError;
use crate::loader::raw;
use crate::memory::Memory;

fn run_system(word: u32) -> (Cpu, Result<Outcome, EmuError>) {
    let mut memory = Memory::new(&raw::load(Vec::new()).expect("programa vazio"));
    let mut cpu = Cpu::new(0x10000);
    let instruction = decode(word).expect("instrução suportada");
    let outcome = execute(&mut cpu, &mut memory, instruction);
    (cpu, outcome)
}

#[test]
fn service_call_stops_after_the_instruction() {
    let (cpu, outcome) = run_system(0xD400_1001 /* svc #0x80 */);
    assert_eq!(outcome, Ok(Outcome::Syscall));
    assert_eq!(cpu.pc, 0x10004);
}

#[test]
fn breakpoint_is_an_error() {
    let (cpu, outcome) = run_system(0xD420_0020 /* brk #1 */);
    assert_eq!(outcome, Err(EmuError::Breakpoint { pc: 0x10000 }));
    assert_eq!(cpu.pc, 0x10000);
}
