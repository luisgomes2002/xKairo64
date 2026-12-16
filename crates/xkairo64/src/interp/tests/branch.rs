use super::{Outcome, run};
use crate::cpu::{Cpu, Flags, RETURN_ADDRESS};
use crate::decode::{Cond, Width};

#[test]
fn branch_and_ret() {
    let mut cpu = Cpu::new(0x10004);
    run(&mut cpu, 0x17FF_FFFF); // B -4
    assert_eq!(cpu.pc, 0x10000);

    assert_eq!(cpu.x(30), RETURN_ADDRESS);
    assert_eq!(run(&mut cpu, 0xD65F_03C0), Some(Outcome::Return));
    assert_eq!(cpu.pc, RETURN_ADDRESS);

    cpu.set_x(5, Width::X, 0x10008);
    assert_eq!(run(&mut cpu, 0xD65F_00A0), Some(Outcome::Continue)); // RET X5
    assert_eq!(cpu.pc, 0x10008);
}

#[test]
fn conditions() {
    // Para cada condição, o bit `NZCV` de cada combinação em que ela vale.
    let expected = [
        (Cond::Eq, 0xF0F0),
        (Cond::Ne, 0x0F0F),
        (Cond::Cs, 0xCCCC),
        (Cond::Cc, 0x3333),
        (Cond::Mi, 0xFF00),
        (Cond::Pl, 0x00FF),
        (Cond::Vs, 0xAAAA),
        (Cond::Vc, 0x5555),
        (Cond::Hi, 0x0C0C),
        (Cond::Ls, 0xF3F3),
        (Cond::Ge, 0xAA55),
        (Cond::Lt, 0x55AA),
        (Cond::Gt, 0x0A05),
        (Cond::Le, 0xF5FA),
        (Cond::Al, 0xFFFF),
        (Cond::Nv, 0xFFFF),
    ];
    for (cond, table) in expected {
        for nzcv in 0..16_u16 {
            let flags = Flags {
                n: nzcv & 8 != 0,
                z: nzcv & 4 != 0,
                c: nzcv & 2 != 0,
                v: nzcv & 1 != 0,
            };
            assert_eq!(
                cond.holds(flags),
                table >> nzcv & 1 == 1,
                "{cond:?} {nzcv:04b}"
            );
        }
    }
}

/// O `PC` depois de `word`, partindo de `0x10000`.
fn next_pc(x0: u64, word: u32) -> u64 {
    let mut cpu = Cpu::new(0x10000);
    cpu.set_x(0, Width::X, x0);
    cpu.set_x(1, Width::X, x0);
    cpu.set_x(2, Width::X, x0);
    run(&mut cpu, word);
    cpu.pc
}

#[test]
fn conditional_branches() {
    assert_eq!(next_pc(0, 0x5400_0040 /* b.eq .+8 */), 0x10004);
    assert_eq!(next_pc(0, 0x54FF_FFCD /* b.le .-8 */), 0x10004);
    assert_eq!(next_pc(0, 0xB400_0080 /* cbz x0, .+16 */), 0x10010);
    assert_eq!(next_pc(1, 0xB400_0080 /* cbz x0, .+16 */), 0x10004);
    assert_eq!(next_pc(1 << 32, 0x3400_0080 /* cbz w0, .+16 */), 0x10010);
    assert_eq!(next_pc(1, 0x35FF_FFE1 /* cbnz w1, .-4 */), 0xFFFC);
    assert_eq!(next_pc(0, 0x35FF_FFE1 /* cbnz w1, .-4 */), 0x10004);
    assert_eq!(next_pc(0, 0xB608_0040 /* tbz x0, #33, .+8 */), 0x10008);
    assert_eq!(
        next_pc(1 << 33, 0xB608_0040 /* tbz x0, #33, .+8 */),
        0x10004
    );
    assert_eq!(next_pc(1, 0x3700_0042 /* tbnz w2, #0, .+8 */), 0x10008);
    assert_eq!(next_pc(2, 0x3700_0042 /* tbnz w2, #0, .+8 */), 0x10004);

    let mut cpu = Cpu::new(0x10000);
    cpu.flags.z = true;
    run(&mut cpu, 0x5400_0040 /* b.eq .+8 */);
    assert_eq!(cpu.pc, 0x10008);
}

#[test]
fn calls_save_the_return_address() {
    let mut cpu = Cpu::new(0x10000);
    run(&mut cpu, 0x9400_0002 /* bl .+8 */);
    assert_eq!((cpu.x(30), cpu.pc), (0x10004, 0x10008));

    // `BLR X30` usa o valor antigo como destino, antes de escrever o retorno.
    cpu.set_x(30, Width::X, 0x20000);
    run(&mut cpu, 0xD63F_03C0 /* blr x30 */);
    assert_eq!((cpu.x(30), cpu.pc), (0x1000C, 0x20000));

    cpu.set_x(5, Width::X, 0x10040);
    run(&mut cpu, 0xD61F_00A0 /* br x5 */);
    assert_eq!((cpu.x(30), cpu.pc), (0x1000C, 0x10040));

    // Só o `RET` encerra o programa.
    cpu.set_x(5, Width::X, RETURN_ADDRESS);
    assert_eq!(
        run(&mut cpu, 0xD61F_00A0 /* br x5 */),
        Some(Outcome::Continue)
    );
}
