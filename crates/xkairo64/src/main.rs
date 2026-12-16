//! Versão de terminal: roda um programa até o fim. De um `.bin` mostra os registradores.

use std::ffi::OsString;
use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use xkairo64::host::console::{write_output, write_text};
use xkairo64::loader::{ImageKind, load_file};
use xkairo64::machine::{Machine, Status};
use xkairo64::report;

const USAGE: &str = "usage: xkairo64 <file> | --version";
const VERSION: &str = concat!("xkairo64 ", env!("CARGO_PKG_VERSION"), "\n");

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let [path] = args.as_slice() else {
        return fail(USAGE, 2);
    };
    if path == "--version" {
        return match write_text(VERSION) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => fail(&format!("cannot write output: {error}"), 1),
        };
    }
    let image = match load_file(Path::new(path)) {
        Ok(image) => image,
        Err(error) => return fail(&error.to_string(), 1),
    };
    let mut machine = Machine::new(image);
    let status = *machine.run();
    // O que o programa escreveu aparece mesmo quando ele falha depois.
    if let Err(error) = write_output(machine.output()) {
        return fail(&format!("cannot write output: {error}"), 1);
    }
    let code = match status {
        Status::Failed(error) => return fail(&error.to_string(), 1),
        Status::Finished { code } => code,
        // `run` só volta quando o programa termina ou falha.
        Status::Ready => return fail("the program did not finish", 1),
    };
    // Um Mach-O mostra só o que escreveu, como no sistema de verdade.
    if machine.kind() == ImageKind::Raw
        && let Err(error) = write_text(&report::registers(machine.cpu()))
    {
        return fail(&format!("cannot write output: {error}"), 1);
    }
    ExitCode::from(code)
}

fn fail(message: &str, code: u8) -> ExitCode {
    // `eprintln!` entraria em pânico se a saída de erro estivesse fechada.
    let _ = writeln!(io::stderr(), "{message}");
    ExitCode::from(code)
}
