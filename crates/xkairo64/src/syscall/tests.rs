use super::*;
use crate::decode::Width;
use crate::loader::raw::{self, LOAD_ADDRESS};

/// O programa carregado é o próprio texto a escrever.
fn memory() -> Memory {
    Memory::new(&raw::load(b"hi!\n".to_vec()).expect("programa válido"))
}

fn cpu(number: u64, [x0, x1, x2]: [u64; 3]) -> Cpu {
    let mut cpu = Cpu::new(LOAD_ADDRESS);
    for (index, value) in [(16, number), (0, x0), (1, x1), (2, x2)] {
        cpu.set_x(index, Width::X, value);
    }
    cpu
}

/// Faz um `write` com uma saída vazia e devolve o que sobrou.
fn write_once(arguments: [u64; 3]) -> (Cpu, Output, Result<Effect, EmuError>) {
    let mut cpu = cpu(4, arguments);
    let mut output = Output::default();
    let effect = dispatch(&mut cpu, &memory(), &mut output, 0x20000);
    (cpu, output, effect)
}

fn chunk(stream: Stream, bytes: &[u8]) -> Chunk {
    Chunk {
        stream,
        bytes: bytes.to_vec(),
    }
}

#[test]
fn write_copies_bytes() {
    let memory = memory();
    let mut output = Output::default();
    // O `fd` é um `int`: os 32 bits de cima de `X0` não contam.
    for fd in [1, 1, 2, 0xFFFF_FFFF_0000_0001] {
        let mut cpu = cpu(4, [fd, LOAD_ADDRESS, 4]);
        cpu.flags.c = true;
        let effect = dispatch(&mut cpu, &memory, &mut output, 0);
        assert_eq!(effect, Ok(Effect::Continue));
        assert_eq!((cpu.x(0), cpu.flags.c), (4, false));
    }
    let expected = [
        chunk(Stream::Out, b"hi!\nhi!\n"),
        chunk(Stream::Err, b"hi!\n"),
        chunk(Stream::Out, b"hi!\n"),
    ];
    assert_eq!(output.chunks(), expected);
}

#[test]
fn bad_fd() {
    let (cpu, output, effect) = write_once([99, LOAD_ADDRESS, 4]);
    assert_eq!(effect, Ok(Effect::Continue));
    assert_eq!((cpu.x(0), cpu.flags.c), (9, true));
    assert!(output.chunks().is_empty());
}

#[test]
fn bad_buffer() {
    let (cpu, output, effect) = write_once([1, 8, 4]);
    assert_eq!(effect, Ok(Effect::Continue));
    assert_eq!((cpu.x(0), cpu.flags.c), (14, true));
    assert!(output.chunks().is_empty());
}

#[test]
fn empty_write_needs_no_buffer() {
    let (cpu, output, _) = write_once([1, 8, 0]);
    assert_eq!((cpu.x(0), cpu.flags.c), (0, false));
    assert!(output.chunks().is_empty());
}

#[test]
fn huge_len() {
    let (_, output, effect) = write_once([1, LOAD_ADDRESS, u64::MAX]);
    let error = EmuError::OutputLimit {
        limit: OUTPUT_LIMIT,
        pc: 0x20000,
    };
    assert_eq!(effect, Err(error));
    assert!(output.chunks().is_empty());
}

#[test]
fn output_limit() {
    // A pilha serve de buffer: tem exatamente 1 MiB.
    let memory = memory();
    let mut output = Output::default();
    let stack = raw::STACK_TOP - OUTPUT_LIMIT as u64;
    let mut full = cpu(4, [1, stack, OUTPUT_LIMIT as u64]);
    assert!(dispatch(&mut full, &memory, &mut output, 0).is_ok());
    let mut more = cpu(4, [1, LOAD_ADDRESS, 1]);
    assert!(dispatch(&mut more, &memory, &mut output, 0).is_err());
}

#[test]
fn exit_keeps_low_byte() {
    let mut cpu = cpu(1, [0x107, 0, 0]);
    let effect = dispatch(&mut cpu, &memory(), &mut Output::default(), 0);
    assert_eq!(effect, Ok(Effect::Exit(7)));
}

#[test]
fn unknown_syscall() {
    let mut cpu = cpu(999, [0; 3]);
    let effect = dispatch(&mut cpu, &memory(), &mut Output::default(), 0x20000);
    let error = EmuError::UnknownSyscall {
        number: 999,
        pc: 0x20000,
    };
    assert_eq!(effect, Err(error));
}
