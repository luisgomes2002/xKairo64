//! Núcleo do emulador xKairo64: decodifica e executa ARM64. Não sabe que existe uma janela.

pub mod cpu;
pub mod decode;
pub mod error;
pub mod host;
pub mod interp;
pub mod loader;
pub mod machine;
pub mod memory;
pub mod report;
pub mod syscall;
