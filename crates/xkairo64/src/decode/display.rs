//! O texto em assembly de cada instrução.

use std::fmt;

use super::{
    Access, Address, AluOp, Cond, Extend, Instruction, LogicOp, MoveKind, Operand, SelectKind,
    ShiftKind, Width,
};

/// Registrador 31 é `SP` ou `XZR` conforme a instrução.
#[derive(Clone, Copy)]
enum Reg31 {
    Sp,
    Zero,
}

fn name(width: Width, index: u8, reg31: Reg31) -> String {
    let prefix = match width {
        Width::W => "W",
        Width::X => "X",
    };
    match (index, reg31, width) {
        (31, Reg31::Sp, Width::X) => "SP".to_string(),
        (31, Reg31::Sp, Width::W) => "WSP".to_string(),
        (31, Reg31::Zero, _) => format!("{prefix}ZR"),
        _ => format!("{prefix}{index}"),
    }
}

impl fmt::Display for AluOp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            AluOp::Add => "ADD",
            AluOp::Sub => "SUB",
        })
    }
}

impl fmt::Display for ShiftKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            ShiftKind::Lsl => "LSL",
            ShiftKind::Lsr => "LSR",
            ShiftKind::Asr => "ASR",
            ShiftKind::Ror => "ROR",
        })
    }
}

impl fmt::Display for Extend {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Extend::Uxtb => "UXTB",
            Extend::Uxth => "UXTH",
            Extend::Uxtw => "UXTW",
            Extend::Uxtx => "UXTX",
            Extend::Sxtb => "SXTB",
            Extend::Sxth => "SXTH",
            Extend::Sxtw => "SXTW",
            Extend::Sxtx => "SXTX",
        })
    }
}

impl fmt::Display for MoveKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            MoveKind::Movz => "MOVZ",
            MoveKind::Movn => "MOVN",
            MoveKind::Movk => "MOVK",
        })
    }
}

impl fmt::Display for Cond {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Cond::Eq => "EQ",
            Cond::Ne => "NE",
            Cond::Cs => "CS",
            Cond::Cc => "CC",
            Cond::Mi => "MI",
            Cond::Pl => "PL",
            Cond::Vs => "VS",
            Cond::Vc => "VC",
            Cond::Hi => "HI",
            Cond::Ls => "LS",
            Cond::Ge => "GE",
            Cond::Lt => "LT",
            Cond::Gt => "GT",
            Cond::Le => "LE",
            Cond::Al => "AL",
            Cond::Nv => "NV",
        })
    }
}

impl fmt::Display for SelectKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            SelectKind::Csel => "CSEL",
            SelectKind::Csinc => "CSINC",
            SelectKind::Csinv => "CSINV",
            SelectKind::Csneg => "CSNEG",
        })
    }
}

impl fmt::Display for LogicOp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            LogicOp::And => "AND",
            LogicOp::Orr => "ORR",
            LogicOp::Eor => "EOR",
            LogicOp::Ands => "ANDS",
        })
    }
}

fn shifted(
    f: &mut fmt::Formatter<'_>,
    width: Width,
    rm: u8,
    shift: ShiftKind,
    amount: u8,
) -> fmt::Result {
    f.write_str(&name(width, rm, Reg31::Zero))?;
    if shift != ShiftKind::Lsl || amount != 0 {
        write!(f, ", {shift} #{amount}")?;
    }
    Ok(())
}

fn logical(
    f: &mut fmt::Formatter<'_>,
    op: LogicOp,
    width: Width,
    [rd, rn]: [u8; 2],
    operand: Operand,
) -> fmt::Result {
    // Só a forma imediata sem flags escreve no `SP`.
    let destination = match (operand, op) {
        (Operand::Imm(_), LogicOp::And | LogicOp::Orr | LogicOp::Eor) => Reg31::Sp,
        _ => Reg31::Zero,
    };
    let rd = name(width, rd, destination);
    let rn = name(width, rn, Reg31::Zero);
    write!(f, "{op} {rd}, {rn}, ")?;
    match operand {
        Operand::Shifted { rm, shift, amount } => shifted(f, width, rm, shift, amount),
        Operand::Imm(mask) => write!(f, "#{mask:#x}"),
        // O decodificador não gera esta combinação.
        Operand::Extended { .. } => Err(fmt::Error),
    }
}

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

fn load_store(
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

fn pair(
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

fn add_sub(
    f: &mut fmt::Formatter<'_>,
    op: AluOp,
    set_flags: bool,
    width: Width,
    [rd, rn]: [u8; 2],
    operand: Operand,
) -> fmt::Result {
    // Nas formas imediata e estendida o 31 é o `SP`; com flags, o destino é `XZR`.
    let source = match operand {
        Operand::Shifted { .. } => Reg31::Zero,
        _ => Reg31::Sp,
    };
    let destination = if set_flags { Reg31::Zero } else { source };
    let suffix = if set_flags { "S" } else { "" };
    let rd = name(width, rd, destination);
    let rn = name(width, rn, source);
    write!(f, "{op}{suffix} {rd}, {rn}, ")?;
    match operand {
        Operand::Imm(value) if value > 0xFFF => write!(f, "#{}, LSL #12", value >> 12),
        Operand::Imm(value) => write!(f, "#{value}"),
        Operand::Shifted { rm, shift, amount } => shifted(f, width, rm, shift, amount),
        Operand::Extended { rm, extend, amount } => {
            // O registrador estendido só é `X` quando a extensão parte de 64 bits.
            let source = match extend {
                Extend::Uxtx | Extend::Sxtx => width,
                _ => Width::W,
            };
            write!(f, "{}, {extend}", name(source, rm, Reg31::Zero))?;
            if amount != 0 {
                write!(f, " #{amount}")?;
            }
            Ok(())
        }
    }
}

impl fmt::Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Instruction::MoveWide {
                kind,
                width,
                rd,
                imm16,
                shift,
            } => {
                write!(f, "{kind} {}, #{imm16}", name(width, rd, Reg31::Zero))?;
                if shift != 0 {
                    write!(f, ", LSL #{shift}")?;
                }
                Ok(())
            }
            Instruction::AddSub {
                op,
                set_flags,
                width,
                rd,
                rn,
                operand,
            } => add_sub(f, op, set_flags, width, [rd, rn], operand),
            Instruction::Logical {
                op,
                width,
                rd,
                rn,
                operand,
            } => logical(f, op, width, [rd, rn], operand),
            Instruction::Bitfield {
                signed,
                width,
                rd,
                rn,
                immr,
                imms,
            } => {
                let op = if signed { "SBFM" } else { "UBFM" };
                let [rd, rn] = [rd, rn].map(|index| name(width, index, Reg31::Zero));
                write!(f, "{op} {rd}, {rn}, #{immr}, #{imms}")
            }
            Instruction::Adr { page, rd, offset } => {
                let op = if page { "ADRP" } else { "ADR" };
                write!(f, "{op} {}, {offset:+}", name(Width::X, rd, Reg31::Zero))
            }
            Instruction::Nop => f.write_str("NOP"),
            Instruction::MulAdd {
                op,
                width,
                rd,
                rn,
                rm,
                ra,
            } => {
                let op = match op {
                    AluOp::Add => "MADD",
                    AluOp::Sub => "MSUB",
                };
                let [rd, rn, rm, ra] =
                    [rd, rn, rm, ra].map(|index| name(width, index, Reg31::Zero));
                write!(f, "{op} {rd}, {rn}, {rm}, {ra}")
            }
            Instruction::MulHigh { signed, rd, rn, rm } => {
                let op = if signed { "SMULH" } else { "UMULH" };
                let [rd, rn, rm] = [rd, rn, rm].map(|index| name(Width::X, index, Reg31::Zero));
                write!(f, "{op} {rd}, {rn}, {rm}")
            }
            Instruction::Div {
                signed,
                width,
                rd,
                rn,
                rm,
            } => {
                let op = if signed { "SDIV" } else { "UDIV" };
                let [rd, rn, rm] = [rd, rn, rm].map(|index| name(width, index, Reg31::Zero));
                write!(f, "{op} {rd}, {rn}, {rm}")
            }
            Instruction::LoadStore {
                access,
                size,
                rt,
                rn,
                address,
            } => load_store(f, access, size, [rt, rn], address),
            Instruction::Pair {
                access,
                size,
                rt,
                rt2,
                rn,
                address,
            } => pair(f, access, size, [rt, rt2, rn], address),
            Instruction::CondSelect {
                kind,
                width,
                rd,
                rn,
                rm,
                cond,
            } => {
                let [rd, rn, rm] = [rd, rn, rm].map(|index| name(width, index, Reg31::Zero));
                write!(f, "{kind} {rd}, {rn}, {rm}, {cond}")
            }
            Instruction::B { offset } => write!(f, "B {offset:+}"),
            Instruction::BCond { cond, offset } => write!(f, "B.{cond} {offset:+}"),
            Instruction::Cbz {
                nonzero,
                width,
                rt,
                offset,
            } => {
                let op = if nonzero { "CBNZ" } else { "CBZ" };
                write!(f, "{op} {}, {offset:+}", name(width, rt, Reg31::Zero))
            }
            Instruction::Tbz {
                nonzero,
                rt,
                bit,
                offset,
            } => {
                let op = if nonzero { "TBNZ" } else { "TBZ" };
                let width = if bit < 32 { Width::W } else { Width::X };
                write!(
                    f,
                    "{op} {}, #{bit}, {offset:+}",
                    name(width, rt, Reg31::Zero)
                )
            }
            Instruction::Bl { offset } => write!(f, "BL {offset:+}"),
            Instruction::Br { rn } => write!(f, "BR {}", name(Width::X, rn, Reg31::Zero)),
            Instruction::Blr { rn } => write!(f, "BLR {}", name(Width::X, rn, Reg31::Zero)),
            Instruction::Ret { rn: 30 } => f.write_str("RET"),
            Instruction::Ret { rn } => write!(f, "RET {}", name(Width::X, rn, Reg31::Zero)),
        }
    }
}
