//! A saída do programa emulado no console de quem chamou o emulador.

use std::io::{self, Write};

use crate::syscall::{Output, Stream};

/// Repete cada trecho na saída que o programa escolheu, na ordem.
pub fn write_output(output: &Output) -> io::Result<()> {
    for chunk in output.chunks() {
        match chunk.stream {
            Stream::Out => write_all(&mut io::stdout().lock(), &chunk.bytes)?,
            Stream::Err => write_all(&mut io::stderr().lock(), &chunk.bytes)?,
        }
    }
    Ok(())
}

/// Texto do próprio emulador, na saída padrão.
pub fn write_text(text: &str) -> io::Result<()> {
    write_all(&mut io::stdout().lock(), text.as_bytes())
}

// Descarrega a cada trecho para a ordem entre as duas saídas se manter.
fn write_all(out: &mut impl Write, bytes: &[u8]) -> io::Result<()> {
    out.write_all(bytes)?;
    out.flush()
}
