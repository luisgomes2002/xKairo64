//! Texto das cargas e gravações.

use std::fmt;

use super::{Reg31, name};
use crate::decode::{Access, Address, Extend, Width};

fn memory_operand(f: &mut fmt::Formatter<'_>, rn: u8, address: Address) -> fmt::Result {
    let base = name(Width::X, rn, Reg31::Sp);
    match address {
        Address::Offset(0) | Address::Unscaled(0) => write!(f, "[{base}]"),
        Address::Offset(offset) | Address::Unscaled(offset) => write!(f, "[{base}, #{offset}]"),
        Address::PreIndex(offset) => write!(f, "[{base}, #{offset}]!"),
        Address::PostIndex(offset) => write!(f, "[{base}], #{offset}"),
        Address::Register { rm, extend, amount } => {
            let width = match extend {
                Extend::Uxtx | Extend::Sxtx => Width::X,
                _ => Width::W,
            };
            write!(f, "[{base}, {}", name(width, rm, Reg31::Zero))?;
            // `UXTX` é o deslocamento comum, escrito como `LSL`.
            match (extend, amount) {
                (Extend::Uxtx, 0) => {}
                (Extend::Uxtx, _) => write!(f, ", LSL #{amount}")?,
                (_, 0) => write!(f, ", {extend}")?,
                _ => write!(f, ", {extend} #{amount}")?,
            }
            f.write_str("]")
        }
    }
}

pub(super) fn load_store(
    f: &mut fmt::Formatter<'_>,
    access: Access,
    size: u8,
    [rt, rn]: [u8; 2],
    address: Address,
) -> fmt::Result {
    let (verb, sign) = match access {
        Access::Load => ("LD", ""),
        Access::LoadSigned(_) => ("LD", "S"),
        Access::Store => ("ST", ""),
    };
    // `LDR` sem escala é `LDUR`.
    let mode = if matches!(address, Address::Unscaled(_)) {
        "UR"
    } else {
        "R"
    };
    let suffix = match size {
        1 => "B",
        2 => "H",
        4 if sign == "S" => "W",
        _ => "",
    };
    let width = match access {
        Access::LoadSigned(width) => width,
        _ if size == 8 => Width::X,
        _ => Width::W,
    };
    let rt = name(width, rt, Reg31::Zero);
    write!(f, "{verb}{mode}{sign}{suffix} {rt}, ")?;
    memory_operand(f, rn, address)
}

pub(super) fn pair(
    f: &mut fmt::Formatter<'_>,
    access: Access,
    size: u8,
    [rt, rt2, rn]: [u8; 3],
    address: Address,
) -> fmt::Result {
    let (op, width) = match access {
        Access::Load if size == 8 => ("LDP", Width::X),
        Access::Load => ("LDP", Width::W),
        Access::LoadSigned(width) => ("LDPSW", width),
        Access::Store if size == 8 => ("STP", Width::X),
        Access::Store => ("STP", Width::W),
    };
    let [rt, rt2] = [rt, rt2].map(|index| name(width, index, Reg31::Zero));
    write!(f, "{op} {rt}, {rt2}, ")?;
    memory_operand(f, rn, address)
}

pub(super) fn load_literal(
    f: &mut fmt::Formatter<'_>,
    access: Access,
    size: u8,
    rt: u8,
    offset: i64,
) -> fmt::Result {
    let (op, width) = match access {
        Access::LoadSigned(width) => ("LDRSW", width),
        _ if size == 8 => ("LDR", Width::X),
        _ => ("LDR", Width::W),
    };
    write!(f, "{op} {}, {offset:+}", name(width, rt, Reg31::Zero))
}
