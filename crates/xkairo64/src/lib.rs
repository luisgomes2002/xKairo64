//! Núcleo do emulador xKairo64: decodifica e executa ARM64. Não sabe que existe uma janela.

pub mod cpu;
pub mod decode;
pub mod interp;
