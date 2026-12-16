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

fn program(name: &str) -> String {
    format!("{}/../../tests/programs/{name}", env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn write_goes_to_the_terminal_before_the_registers() {
    let output = run(&[&program("write.bin")]);
    assert_eq!(output.status.code(), Some(0));
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.starts_with("hello from ARM\nX0  = "), "{text}");
    assert_eq!(text.lines().count(), 34);
}

#[test]
fn output_is_shown_before_a_failure() {
    // ADR X1, . / MOVZ X0, #1 / MOVZ X2, #4 / MOVZ X16, #4 / SVC #0x80 / palavra inválida
    let words: [u32; 6] = [
        0x1000_0001,
        0xD280_0020,
        0xD280_0082,
        0xD280_0090,
        0xD400_1001,
        0,
    ];
    let file = temp_file("fail-after-write", &words.map(u32::to_le_bytes).concat());
    let output = run(&[&file.to_string_lossy()]);
    fs::remove_file(&file).expect("apagar o arquivo de teste");
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(output.stdout, words[0].to_le_bytes());
    assert!(String::from_utf8_lossy(&output.stderr).contains("unknown instruction"));
}

#[test]
fn exit_code_reaches_the_shell() {
    // MOVZ X0, #3 / MOVZ X16, #1 / SVC #0x80
    let words: [u32; 3] = [0xD280_0060, 0xD280_0030, 0xD400_1001];
    let file = temp_file("exit", &words.map(u32::to_le_bytes).concat());
    let output = run(&[&file.to_string_lossy()]);
    fs::remove_file(&file).expect("apagar o arquivo de teste");
    assert_eq!(output.status.code(), Some(3));
}

/// Os executáveis iOS dão a mesma saída e o mesmo código que o C compilado para Linux.
#[test]
fn ios_programs_match_the_native_result() {
    let hello = ("hello", "hello, iOS\n", "", 0);
    let globals = (
        "globals",
        "constant table\nwritable table\n",
        "to stderr\n",
        7,
    );
    for (name, out, err, code) in [hello, globals] {
        for level in ["", "-O0"] {
            let output = run(&[&program(&format!("{name}{level}.macho"))]);
            // Um Mach-O não mostra os registradores: só o que o programa escreveu.
            assert_eq!(
                String::from_utf8_lossy(&output.stdout),
                out,
                "{name}{level}"
            );
            assert_eq!(
                String::from_utf8_lossy(&output.stderr),
                err,
                "{name}{level}"
            );
            assert_eq!(output.status.code(), Some(code), "{name}{level}");
        }
    }
}

#[test]
fn truncated_macho_is_reported() {
    let file = temp_file("truncated.macho", &[0xCF, 0xFA, 0xED, 0xFE, 0, 0, 0, 0]);
    let path = file.to_string_lossy().into_owned();
    let error = run_failing(&path);
    fs::remove_file(&file).expect("apagar o arquivo de teste");
    assert!(error.contains(&path), "{error}");
}

#[test]
fn version_is_shown() {
    let output = run(&["--version"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "xkairo64 0.2.0\n");
}
