//! O texto que o emulador mostra sobre o programa. Só formata; quem escreve é o `host`.

use std::fmt::Write;

use crate::cpu::Cpu;

/// Os registradores, um por linha.
pub fn registers(cpu: &Cpu) -> String {
    let mut text = String::new();
    let general = (0..31).map(|index| (format!("X{index}"), cpu.x(index)));
    let special = [("SP".to_string(), cpu.sp), ("PC".to_string(), cpu.pc)];
    for (name, value) in general.chain(special) {
        // Escrever numa `String` não falha.
        let _ = writeln!(text, "{name:<3} = 0x{value:016x}");
    }
    text
}
