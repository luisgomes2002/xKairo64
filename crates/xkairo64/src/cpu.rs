//! Registradores da CPU. As flags `NZCV` entram quando houver instrução que as mude.

use crate::decode::Width;

/// Valor inicial de `X30`: um `RET` para cá encerra o programa.
pub const RETURN_ADDRESS: u64 = 0xFFFF_FFFF_FFFF_FFF0;

/// O número de registrador que significa `XZR` ou `SP`, conforme a instrução.
const REG31: u8 = 31;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cpu {
    x: [u64; 31],
    pub sp: u64,
    pub pc: u64,
}

impl Cpu {
    pub fn new(pc: u64) -> Self {
        let mut x = [0; 31];
        x[30] = RETURN_ADDRESS;
        Self { x, sp: 0, pc }
    }

    /// Lê `Xn`; o 31 é `XZR` e vale zero.
    pub fn x(&self, index: u8) -> u64 {
        self.x.get(usize::from(index)).copied().unwrap_or(0)
    }

    /// Escreve em `Xn` ou `Wn`; o 31 é `XZR` e descarta o valor.
    pub fn set_x(&mut self, index: u8, width: Width, value: u64) {
        if let Some(register) = self.x.get_mut(usize::from(index)) {
            *register = truncate(width, value);
        }
    }

    /// Como [`Cpu::x`], mas o 31 é o `SP`.
    pub fn x_or_sp(&self, index: u8) -> u64 {
        if index == REG31 {
            return self.sp;
        }
        self.x(index)
    }

    /// Como [`Cpu::set_x`], mas o 31 é o `SP`.
    pub fn set_x_or_sp(&mut self, index: u8, width: Width, value: u64) {
        if index == REG31 {
            self.sp = truncate(width, value);
            return;
        }
        self.set_x(index, width, value);
    }
}

/// Escrever em um registrador `W` zera os 32 bits de cima.
fn truncate(width: Width, value: u64) -> u64 {
    match width {
        Width::W => u64::from(value as u32),
        Width::X => value,
    }
}
