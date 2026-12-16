//! Texto dos desvios, chamadas e retornos.

use std::fmt;

use super::{Reg31, name};
use crate::decode::{Cond, Width};

pub(super) fn b_cond(f: &mut fmt::Formatter<'_>, cond: Cond, offset: i64) -> fmt::Result {
    write!(f, "B.{cond} {offset:+}")
}

pub(super) fn cbz(
    f: &mut fmt::Formatter<'_>,
    nonzero: bool,
    width: Width,
    rt: u8,
    offset: i64,
) -> fmt::Result {
    let op = if nonzero { "CBNZ" } else { "CBZ" };
    write!(f, "{op} {}, {offset:+}", name(width, rt, Reg31::Zero))
}

pub(super) fn tbz(
    f: &mut fmt::Formatter<'_>,
    nonzero: bool,
    rt: u8,
    bit: u8,
    offset: i64,
) -> fmt::Result {
    let op = if nonzero { "TBNZ" } else { "TBZ" };
    let width = if bit < 32 { Width::W } else { Width::X };
    write!(
        f,
        "{op} {}, #{bit}, {offset:+}",
        name(width, rt, Reg31::Zero)
    )
}

/// `BR`, `BLR` e `RET`: o destino vem de um registrador.
pub(super) fn register(f: &mut fmt::Formatter<'_>, op: &str, rn: u8) -> fmt::Result {
    write!(f, "{op} {}", name(Width::X, rn, Reg31::Zero))
}
