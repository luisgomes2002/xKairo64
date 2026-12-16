//! Versão de terminal: roda um programa até o fim e mostra os registradores.

use std::ffi::OsString;
use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use xkairo64::cpu::Cpu;
use xkairo64::host::file::load_program;
use xkairo64::machine::{Machine, Status};

const USAGE: &str = "uso: xkairo64 <arquivo>";

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let [path] = args.as_slice() else {
        return fail(USAGE, 2);
    };
    let program = match load_program(Path::new(path)) {
        Ok(program) => program,
        Err(error) => return fail(&error.to_string(), 1),
    };
    let mut machine = Machine::new(program);
    if let Status::Failed(error) = *machine.run() {
        return fail(&error.to_string(), 1);
    }
    match print_registers(machine.cpu()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => fail(&format!("não foi possível escrever a saída: {error}"), 1),
    }
}

fn fail(message: &str, code: u8) -> ExitCode {
    // `eprintln!` entraria em pânico se a saída de erro estivesse fechada.
    let _ = writeln!(io::stderr(), "{message}");
    ExitCode::from(code)
}

fn print_registers(cpu: &Cpu) -> io::Result<()> {
    let mut out = io::stdout().lock();
    for index in 0..31 {
        let name = format!("X{index}");
        writeln!(out, "{name:<3} = 0x{:016x}", cpu.x(index))?;
    }
    writeln!(out, "SP  = 0x{:016x}", cpu.sp)?;
    writeln!(out, "PC  = 0x{:016x}", cpu.pc)
}
