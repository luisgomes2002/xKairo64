//! Roda o executável de terminal de verdade.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

const TIME_LIMIT: Duration = Duration::from_secs(10);

fn run(args: &[&str]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_xkairo64"))
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("iniciar o emulador");
    let deadline = Instant::now() + TIME_LIMIT;
    // A saída cabe no buffer do sistema, então dá para esperar o fim antes de ler.
    while child.try_wait().expect("consultar o processo").is_none() {
        if Instant::now() > deadline {
            child.kill().expect("encerrar o emulador");
            panic!("o emulador passou de {TIME_LIMIT:?}");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    child.wait_with_output().expect("ler a saída")
}

fn temp_file(name: &str, contents: &[u8]) -> PathBuf {
    let file = std::env::temp_dir().join(format!("xkairo64-cli-{}-{name}", std::process::id()));
    fs::write(&file, contents).expect("gravar o arquivo de teste");
    file
}

/// Roda um arquivo que deve falhar e devolve a saída de erro.
fn run_failing(file: &str) -> String {
    let output = run(&[file]);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn prints_registers_of_the_sum() {
    let output = run(&[concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/programs/soma.bin"
    )]);
    assert_eq!(output.status.code(), Some(0));
    let text = String::from_utf8_lossy(&output.stdout);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 33);
    assert_eq!(lines[0], "X0  = 0x0000000000000005");
    assert_eq!(lines[1], "X1  = 0x0000000000000003");
    assert_eq!(lines[30], "X30 = 0xfffffffffffffff0");
    assert_eq!(lines[31], "SP  = 0x0000000080000000");
    assert_eq!(lines[32], "PC  = 0xfffffffffffffff0");
}

#[test]
fn wrong_argument_count_shows_usage() {
    for args in [&[][..], &["a", "b"][..]] {
        let output = run(args);
        assert_eq!(output.status.code(), Some(2));
        assert!(String::from_utf8_lossy(&output.stderr).contains("usage: xkairo64 <file>"));
    }
}

#[test]
fn unknown_instruction_is_reported() {
    let file = temp_file("unknown", &[0; 4]);
    let error = run_failing(&file.to_string_lossy());
    fs::remove_file(&file).expect("apagar o arquivo de teste");
    assert!(error.contains("0x0000000000010000: bytes 00 00 00 00"));
}

#[test]
fn missing_file_is_reported() {
    assert!(run_failing("nao-existe.bin").contains("nao-existe.bin"));
}

#[test]
fn bad_size_is_reported() {
    let file = temp_file("odd", &[1, 2, 3]);
    let error = run_failing(&file.to_string_lossy());
    fs::remove_file(&file).expect("apagar o arquivo de teste");
    assert!(error.contains("3 bytes, not a multiple of 4"));
}

/// Os programas em C dão no emulador o mesmo valor que compilados nativamente.
#[test]
fn c_programs_match_the_native_result() {
    let programs = [("sum", 55_u64), ("fib", 610), ("text", 419)];
    for (name, expected) in programs {
        for level in ["", "-O0"] {
            let root = env!("CARGO_MANIFEST_DIR");
            let file = format!("{root}/../../tests/programs/{name}{level}.bin");
            let output = run(&[&file]);
            assert_eq!(output.status.code(), Some(0), "{name}{level}");
            let text = String::from_utf8_lossy(&output.stdout);
            let first = text.lines().next();
            let line = format!("X0  = 0x{expected:016x}");
            assert_eq!(first, Some(line.as_str()), "{name}{level}");
        }
    }
}
