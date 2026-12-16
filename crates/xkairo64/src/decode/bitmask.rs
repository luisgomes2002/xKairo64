//! Os imediatos das instruções lógicas: um elemento de uns, girado e repetido.

use super::Width;

/// `None` para as combinações reservadas.
pub fn decode_bit_mask(n: bool, immr: u8, imms: u8, width: Width) -> Option<u64> {
    if n && width == Width::W {
        return None;
    }
    // O tamanho do elemento vem da posição do bit mais alto de `N:NOT(imms)`.
    let combined = (u32::from(n) << 6) | (u32::from(!imms) & 0x3F);
    if combined < 2 {
        return None;
    }
    let size = 1_u32 << (31 - combined.leading_zeros());
    let levels = size - 1;
    let ones = u32::from(imms) & levels;
    let rotation = u32::from(immr) & levels;
    if ones == levels {
        return None;
    }
    let element_mask = u64::MAX >> (64 - size);
    let mut value = (1_u64 << (ones + 1)) - 1;
    if rotation != 0 {
        value = ((value >> rotation) | (value << (size - rotation))) & element_mask;
    }
    let mut filled = size;
    while filled < 64 {
        value |= value << filled;
        filled *= 2;
    }
    Some(value & width.mask())
}
