use super::*;
use crate::cpu::{Cpu, Flags, RETURN_ADDRESS};
use crate::decode::{Cond, Width, decode};
use crate::memory::Memory;

fn run(cpu: &mut Cpu, word: u32) -> Option<Outcome> {
    let mut memory = Memory::new(0x10000, Vec::new());
    decode(word).and_then(|instruction| execute(cpu, &mut memory, instruction).ok())
}

#[test]
fn movz_replaces_register() {
    let mut cpu = Cpu::new(0x10000);
    cpu.set_x(0, Width::X, u64::MAX);
    run(&mut cpu, 0xD2A0_0020); // MOVZ X0, #1, LSL #16
    assert_eq!(cpu.x(0), 0x10000);
    assert_eq!(cpu.pc, 0x10004);
}

#[test]
fn add_w_zeroes_upper() {
    let mut cpu = Cpu::new(0x10000);
    cpu.set_x(0, Width::X, u64::MAX);
    cpu.set_x(1, Width::X, 0xFFFF_FFFF);
    cpu.set_x(2, Width::X, 1);
    run(&mut cpu, 0x0B02_0020); // ADD W0, W1, W2
    assert_eq!(cpu.x(0), 0);
}

#[test]
fn sub_wraps() {
    let mut cpu = Cpu::new(0x10000);
    cpu.set_x(2, Width::X, 1);
    run(&mut cpu, 0xCB02_03E0); // SUB X0, XZR, X2
    assert_eq!(cpu.x(0), u64::MAX);
}

#[test]
fn asr_w_keeps_sign() {
    let mut cpu = Cpu::new(0x10000);
    cpu.set_x(2, Width::X, 0x8000_0000);
    run(&mut cpu, 0x0B82_13E0); // ADD W0, WZR, W2, ASR #4
    assert_eq!(cpu.x(0), 0x0000_0000_F800_0000);
}

#[test]
fn asr_x_keeps_sign() {
    let mut cpu = Cpu::new(0x10000);
    cpu.set_x(2, Width::X, 1 << 63);
    run(&mut cpu, 0x8B82_13E0); // ADD X0, XZR, X2, ASR #4
    assert_eq!(cpu.x(0), 0xF800_0000_0000_0000);
}

#[test]
fn lsr_w_ignores_upper() {
    let mut cpu = Cpu::new(0x10000);
    cpu.set_x(2, Width::X, 0xFFFF_FFFF_0000_0010);
    run(&mut cpu, 0x0B42_13E0); // ADD W0, WZR, W2, LSR #4
    assert_eq!(cpu.x(0), 1);
}

#[test]
fn register_31_is_sp_or_zero() {
    let mut cpu = Cpu::new(0x10000);
    run(&mut cpu, 0xD100_43FF); // SUB SP, SP, #16
    assert_eq!(cpu.sp, 0xFFFF_FFFF_FFFF_FFF0);

    cpu.sp = 7;
    cpu.set_x(0, Width::X, 5);
    run(&mut cpu, 0x8B1F_03E0); // ADD X0, XZR, XZR
    assert_eq!(cpu.x(0), 0);

    run(&mut cpu, 0xD280_003F); // MOVZ XZR, #1
    assert_eq!((cpu.x(31), cpu.sp), (0, 7));
}

#[test]
fn add_immediate_shifted_and_w_sp() {
    let mut cpu = Cpu::new(0x10000);
    cpu.set_x(1, Width::X, 2);
    run(&mut cpu, 0x9140_0420); // ADD X0, X1, #1, LSL #12
    assert_eq!(cpu.x(0), 0x1002);

    cpu.sp = 0xFFFF_FFFF_0000_0000;
    run(&mut cpu, 0x113F_FC3F); // ADD WSP, W1, #4095
    assert_eq!(cpu.sp, 0x1001);
}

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

fn flags(cpu: &Cpu) -> [u8; 4] {
    let flags = cpu.flags;
    [flags.n, flags.z, flags.c, flags.v].map(u8::from)
}

/// Roda `word` com `X1 = left` e `X2 = right`.
fn with(left: u64, right: u64, word: u32) -> Cpu {
    let mut cpu = Cpu::new(0x10000);
    cpu.set_x(1, Width::X, left);
    cpu.set_x(2, Width::X, right);
    run(&mut cpu, word);
    cpu
}

#[test]
fn addition_and_subtraction_set_flags() {
    let cases = [
        (5, 5, 0xEB02_0020 /* subs x0, x1, x2 */, [0, 1, 1, 0]),
        (0, 1, 0xEB02_0020 /* subs x0, x1, x2 */, [1, 0, 0, 0]),
        (
            u64::MAX,
            1,
            0xAB02_0020, /* adds x0, x1, x2 */
            [0, 1, 1, 0],
        ),
        (
            i64::MAX as u64,
            1,
            0xAB02_0020, /* adds x0, x1, x2 */
            [1, 0, 0, 1],
        ),
        (
            0x8000_0000,
            1,
            0x6B02_0020, /* subs w0, w1, w2 */
            [0, 0, 1, 1],
        ),
        (
            0xFFFF_FFFF,
            1,
            0x2B02_0020, /* adds w0, w1, w2 */
            [0, 1, 1, 0],
        ),
        (5, 5, 0x8B02_0020 /* add x0, x1, x2 */, [0, 0, 0, 0]),
    ];
    for (left, right, word, expected) in cases {
        assert_eq!(flags(&with(left, right, word)), expected, "{word:#010x}");
    }
    assert_eq!(
        with(0xFFFF_FFFF, 1, 0x2B02_0020 /* adds w0, w1, w2 */).x(0),
        0
    );
}

#[test]
fn register_31_with_flags_and_extension() {
    let mut cpu = with(1, 2, 0xAB02_003F /* adds xzr, x1, x2 */);
    assert_eq!(cpu.sp, 0);

    cpu.set_x(1, Width::X, 16);
    run(&mut cpu, 0x8B21_63FF /* add sp, sp, x1 */);
    assert_eq!(cpu.sp, 16);

    run(&mut cpu, 0xF100_43FF /* cmp sp, #16 */);
    assert_eq!(flags(&cpu), [0, 1, 1, 0]);
    assert_eq!(cpu.sp, 16);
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
fn conditional_select() {
    let mut cpu = with(10, 20, 0x9A82_B020 /* csel x0, x1, x2, lt */);
    assert_eq!(cpu.x(0), 20);
    cpu.flags.n = true;
    run(&mut cpu, 0x9A82_B020 /* csel x0, x1, x2, lt */);
    assert_eq!(cpu.x(0), 10);

    let mut cpu = with(10, 20, 0x1A9F_17E0 /* csinc w0, wzr, wzr, ne */);
    assert_eq!(cpu.x(0), 0);
    cpu.flags.z = true;
    run(&mut cpu, 0x1A9F_17E0 /* csinc w0, wzr, wzr, ne */);
    assert_eq!(cpu.x(0), 1);

    // `GE` e `MI`: com `N` ligado o primeiro é falso e o segundo, verdadeiro.
    let mut cpu = with(10, 20, 0xDA82_A020 /* csinv x0, x1, x2, ge */);
    assert_eq!(cpu.x(0), 10);
    cpu.flags.n = true;
    run(&mut cpu, 0xDA82_A020 /* csinv x0, x1, x2, ge */);
    assert_eq!(cpu.x(0), !20);

    assert_eq!(
        with(10, 20, 0xDA82_4420 /* csneg x0, x1, x2, mi */).x(0),
        20_u64.wrapping_neg()
    );
    assert_eq!(with(10, 0, 0xDA82_4420 /* csneg x0, x1, x2, mi */).x(0), 0);
}

/// Roda `word` com o valor dado em `X1` e devolve `X0`.
fn of(x1: u64, word: u32) -> u64 {
    with(x1, 0, word).x(0)
}

#[test]
fn move_wide() {
    let mut cpu = with(0, 0, 0x1280_0000 /* movn w0, #0 */);
    assert_eq!(cpu.x(0), 0xFFFF_FFFF);
    cpu.set_x(0, Width::X, 0x1111_2222_3333_4444);
    run(&mut cpu, 0xF2B7_DDE0 /* movk x0, #0xbeef, lsl #16 */);
    assert_eq!(cpu.x(0), 0x1111_2222_BEEF_4444);
}

#[test]
fn bitfields() {
    assert_eq!(
        of(0x8000_0000, 0x9340_7C20 /* sbfm x0, x1, #0, #31 */),
        0xFFFF_FFFF_8000_0000
    ); // SXTW
    assert_eq!(of(1, 0xD37C_EC20 /* ubfm x0, x1, #60, #59 */), 16); // LSL #4
    assert_eq!(
        of(
            0xFFFF_FFFF_0000_0080,
            0x5303_7C20 /* ubfm w0, w1, #3, #31 */
        ),
        0x10
    ); // LSR #3
    assert_eq!(
        of(0x8000_0000, 0x1304_7C20 /* sbfm w0, w1, #4, #31 */),
        0xF800_0000
    ); // ASR #4
    assert_eq!(
        of(0x80, 0x937C_1C20 /* sbfm x0, x1, #60, #7 */),
        0xFFFF_FFFF_FFFF_F800
    ); // SBFIZ
}

#[test]
fn logic() {
    assert_eq!(of(0x1234, 0x9240_1C20 /* and x0, x1, #0xff */), 0x34);
    assert_eq!(
        of(3, 0xD241_0420 /* eor x0, x1, #0x8000000000000001 */),
        0x8000_0000_0000_0002
    );
    assert_eq!(of(42, 0xAA01_03E0 /* orr x0, xzr, x1 */), 42);
    assert_eq!(
        with(0xF0, 0x80, 0x4AC2_1C20 /* eor w0, w1, w2, ror #7 */).x(0),
        0xF1
    );

    let mut cpu = Cpu::new(0x10000);
    cpu.flags = Flags {
        n: true,
        z: true,
        c: true,
        v: true,
    };
    run(&mut cpu, 0x9240_1C20 /* and x0, x1, #0xff */);
    assert_eq!(flags(&cpu), [1, 1, 1, 1]);
    run(&mut cpu, 0xF240_003F /* ands xzr, x1, #1 */);
    assert_eq!(flags(&cpu), [0, 1, 0, 0]);

    cpu.sp = 7;
    run(&mut cpu, 0xAA01_03E0 /* orr x0, xzr, x1 */);
    assert_eq!(cpu.x(0), 0);
    cpu.set_x(1, Width::X, 0x1009);
    run(
        &mut cpu,
        0x927C_EC3F, /* and sp, x1, #0xfffffffffffffff0 */
    );
    assert_eq!(cpu.sp, 0x1000);
}

#[test]
fn pc_relative_addresses() {
    let mut cpu = Cpu::new(0x10FF8);
    run(&mut cpu, 0x1000_0080 /* adr x0, .+16 */);
    assert_eq!(cpu.x(0), 0x11008);
    run(&mut cpu, 0x9000_0000 /* adrp x0, . */);
    assert_eq!(cpu.x(0), 0x10000);
}

#[test]
fn multiply() {
    let mut cpu = Cpu::new(0x10000);
    cpu.set_x(1, Width::X, 6);
    cpu.set_x(2, Width::X, 7);
    cpu.set_x(3, Width::X, 100);
    run(&mut cpu, 0x9B02_0C20 /* madd x0, x1, x2, x3 */);
    assert_eq!(cpu.x(0), 142);
    run(&mut cpu, 0x1B02_8C20 /* msub w0, w1, w2, w3 */);
    assert_eq!(cpu.x(0), 58);
    cpu.set_x(3, Width::X, 1);
    run(&mut cpu, 0x1B02_8C20 /* msub w0, w1, w2, w3 */);
    assert_eq!(cpu.x(0), 0xFFFF_FFD7);

    assert_eq!(
        with(u64::MAX, 1, 0x9B42_7C20 /* smulh x0, x1, x2 */).x(0),
        u64::MAX
    );
    assert_eq!(
        with(u64::MAX, 2, 0x9BC2_7C20 /* umulh x0, x1, x2 */).x(0),
        1
    );
}

#[test]
fn divide() {
    let minus = |value: i64| (-value) as u64;
    assert_eq!(with(7, 0, 0x9AC2_0C20 /* sdiv x0, x1, x2 */).x(0), 0);
    assert_eq!(with(7, 0, 0x1AC2_0820 /* udiv w0, w1, w2 */).x(0), 0);
    assert_eq!(
        with(minus(7), 2, 0x9AC2_0C20 /* sdiv x0, x1, x2 */).x(0),
        minus(3)
    );
    assert_eq!(
        with(1 << 63, u64::MAX, 0x9AC2_0C20 /* sdiv x0, x1, x2 */).x(0),
        1 << 63
    );
    assert_eq!(
        with(
            0x8000_0000,
            0xFFFF_FFFF,
            0x1AC2_0C20 /* sdiv w0, w1, w2 */
        )
        .x(0),
        0x8000_0000
    );
    // Em `W` os bits de cima não entram na conta.
    assert_eq!(
        with(
            0xFFFF_FFFF_0000_0009,
            2,
            0x1AC2_0820 /* udiv w0, w1, w2 */
        )
        .x(0),
        4
    );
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
