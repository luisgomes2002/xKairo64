use super::*;
use crate::decode::bitmask::decode_bit_mask;

fn text(word: u32) -> Option<String> {
    decode(word).map(|instruction| instruction.to_string())
}

// As palavras deste módulo foram conferidas com o `aarch64-linux-gnu-as`.
fn assert_texts(cases: &[(u32, &str)]) {
    for &(word, expected) in cases {
        assert_eq!(text(word).as_deref(), Some(expected), "{word:#010x}");
    }
}

#[test]
fn decodes_known_words() {
    assert_texts(&[
        (0xD280_0040, "MOVZ X0, #2"),
        (0xD280_0061, "MOVZ X1, #3"),
        (0x5280_0020, "MOVZ W0, #1"),
        (0xD2A0_0020, "MOVZ X0, #1, LSL #16"),
        (0x8B01_0000, "ADD X0, X0, X1"),
        (0xCB02_0020, "SUB X0, X1, X2"),
        (0x4B43_1041, "SUB W1, W2, W3, LSR #4"),
        (0x9100_0420, "ADD X0, X1, #1"),
        (0x9140_0420, "ADD X0, X1, #1, LSL #12"),
        (0xD100_43FF, "SUB SP, SP, #16"),
        (0x1400_0002, "B +8"),
        (0x17FF_FFFF, "B -4"),
        (0xD65F_03C0, "RET"),
        (0xD65F_00A0, "RET X5"),
    ]);
}

#[test]
fn decodes_edge_forms() {
    assert_texts(&[
        (0xD2C0_0020, "MOVZ X0, #1, LSL #32"),
        (0xD2E0_0020, "MOVZ X0, #1, LSL #48"),
        (0x113F_FC3F, "ADD WSP, W1, #4095"),
        (0x8B02_FC20, "ADD X0, X1, X2, LSL #63"),
        (0x0B02_7C20, "ADD W0, W1, W2, LSL #31"),
        (0x8B42_0020, "ADD X0, X1, X2, LSR #0"),
        (0x1600_0000, "B -134217728"),
        (0xD65F_03E0, "RET XZR"),
    ]);
}

#[test]
fn rejects_reserved_and_unknown() {
    let words = [
        0x0000_0000,
        0x52C0_0000, // MOVZ W com deslocamento 32 (reservado)
        0x8BC0_0000, // ADD com deslocamento de tipo 3 (reservado)
        0x0B00_8000, // ADD W deslocado em 32 (reservado)
    ];
    for word in words {
        assert_eq!(decode(word), None, "{word:#010x}");
    }
}

#[test]
fn decodes_flags_and_conditionals() {
    assert_texts(&[
        (0xAB02_0020 /* adds x0, x1, x2 */, "ADDS X0, X1, X2"),
        (0x7100_1483 /* subs w3, w4, #5 */, "SUBS W3, W4, #5"),
        (0xEB02_003F /* subs xzr, x1, x2 */, "SUBS XZR, X1, X2"),
        (
            0x8B29_C108, /* add x8, x8, w9, sxtw */
            "ADD X8, X8, W9, SXTW",
        ),
        (
            0x8B21_63FF, /* add sp, sp, x1 */
            "ADD SP, SP, X1, UXTX",
        ),
        (
            0xCB21_0BE0, /* sub x0, sp, w1, uxtb #2 */
            "SUB X0, SP, W1, UXTB #2",
        ),
        (0xF100_43FF /* cmp sp, #16 */, "SUBS XZR, SP, #16"),
        (0x5400_0040 /* b.eq .+8 */, "B.EQ +8"),
        (0x54FF_FFCD /* b.le .-8 */, "B.LE -8"),
        (0xB400_0080 /* cbz x0, .+16 */, "CBZ X0, +16"),
        (0x35FF_FFE1 /* cbnz w1, .-4 */, "CBNZ W1, -4"),
        (0xB608_0040 /* tbz x0, #33, .+8 */, "TBZ X0, #33, +8"),
        (0x3700_0042 /* tbnz w2, #0, .+8 */, "TBNZ W2, #0, +8"),
        (
            0x9A82_B020, /* csel x0, x1, x2, lt */
            "CSEL X0, X1, X2, LT",
        ),
        (
            0x1A9F_17E0, /* csinc w0, wzr, wzr, ne */
            "CSINC W0, WZR, WZR, NE",
        ),
        (
            0xDA82_A020, /* csinv x0, x1, x2, ge */
            "CSINV X0, X1, X2, GE",
        ),
        (
            0xDA82_4420, /* csneg x0, x1, x2, mi */
            "CSNEG X0, X1, X2, MI",
        ),
    ]);
}

#[test]
fn rejects_reserved_conditionals() {
    // Palavras montadas com um bit reservado ligado.
    let extended_by_five = 0x8B22_1020 /* add x0, x1, w2, uxtb #4 */ | 0x400;
    let branch_with_bit_four = 0x5400_0040 /* b.eq .+8 */ | 0x10;
    for word in [extended_by_five, branch_with_bit_four] {
        assert_eq!(decode(word), None, "{word:#010x}");
    }
}

#[test]
fn decodes_logic_constants_and_bitfields() {
    assert_texts(&[
        (
            0x9240_1C20, /* and x0, x1, #0xff */
            "AND X0, X1, #0xff",
        ),
        (
            0x3200_F3E0, /* orr w0, wzr, #0x55555555 */
            "ORR W0, WZR, #0x55555555",
        ),
        (
            0xD241_0420, /* eor x0, x1, #0x8000000000000001 */
            "EOR X0, X1, #0x8000000000000001",
        ),
        (
            0xF240_003F, /* ands xzr, x1, #1 */
            "ANDS XZR, X1, #0x1",
        ),
        (
            0x927C_EC3F, /* and sp, x1, #0xfffffffffffffff0 */
            "AND SP, X1, #0xfffffffffffffff0",
        ),
        (0xAA01_03E0 /* orr x0, xzr, x1 */, "ORR X0, XZR, X1"),
        (
            0x4AC2_1C20, /* eor w0, w1, w2, ror #7 */
            "EOR W0, W1, W2, ROR #7",
        ),
        (
            0xF2B7_DDE0, /* movk x0, #0xbeef, lsl #16 */
            "MOVK X0, #48879, LSL #16",
        ),
        (0x1280_0000 /* movn w0, #0 */, "MOVN W0, #0"),
        (
            0x9340_7C20, /* sbfm x0, x1, #0, #31 */
            "SBFM X0, X1, #0, #31",
        ),
        (
            0xD37C_EC20, /* ubfm x0, x1, #60, #59 */
            "UBFM X0, X1, #60, #59",
        ),
        (
            0x5303_7C20, /* ubfm w0, w1, #3, #31 */
            "UBFM W0, W1, #3, #31",
        ),
        (0x1000_0080 /* adr x0, .+16 */, "ADR X0, +16"),
        (0x10FF_FFE0 /* adr x0, .-4 */, "ADR X0, -4"),
        (0x9000_0000 /* adrp x0, . */, "ADRP X0, +0"),
        (0xD503_201F /* nop */, "NOP"),
    ]);
}

#[test]
fn rejects_reserved_data_forms() {
    // Palavras montadas com um bit reservado ligado ou desligado.
    let words = [
        0x9340_7C20 /* sbfm x0, x1, #0, #31 */ ^ (1 << 22), // N diferente de sf
        0x5303_7C20 /* ubfm w0, w1, #3, #31 */ | (1 << 21), // immr acima de 31 em W
        0x5303_7C20 /* ubfm w0, w1, #3, #31 */ | (1 << 15), // imms acima de 31 em W
        0x5280_0020 /* movz w0, #1 */ | (1 << 22),          // deslocamento 32 em W
        0x0A02_0020 /* and w0, w1, w2 */ | (1 << 15),       // W deslocado em 32
        0x8A02_0020 /* and x0, x1, x2 */ | (1 << 21),       // BIC
        0x1200_1C20 /* and w0, w1, #0xff */ | (1 << 22),    // N em W
    ];
    for word in words {
        assert_eq!(decode(word), None, "{word:#010x}");
    }
}

#[test]
fn bit_masks() {
    assert_eq!(decode_bit_mask(true, 0, 7, Width::X), Some(0xFF));
    assert_eq!(
        decode_bit_mask(false, 0, 0b11_1100, Width::W),
        Some(0x5555_5555)
    );
    assert_eq!(
        decode_bit_mask(true, 1, 1, Width::X),
        Some(0x8000_0000_0000_0001)
    );
    assert_eq!(decode_bit_mask(true, 0, 7, Width::W), None);
    assert_eq!(decode_bit_mask(true, 0, 0b11_1111, Width::X), None);
}

#[test]
fn decodes_multiply_and_divide() {
    assert_texts(&[
        (
            0x9B02_0C20, /* madd x0, x1, x2, x3 */
            "MADD X0, X1, X2, X3",
        ),
        (
            0x1B02_8C20, /* msub w0, w1, w2, w3 */
            "MSUB W0, W1, W2, W3",
        ),
        (0x9B42_7C20 /* smulh x0, x1, x2 */, "SMULH X0, X1, X2"),
        (0x9BC2_7C20 /* umulh x0, x1, x2 */, "UMULH X0, X1, X2"),
        (0x9AC2_0C20 /* sdiv x0, x1, x2 */, "SDIV X0, X1, X2"),
        (0x1AC2_0820 /* udiv w0, w1, w2 */, "UDIV W0, W1, W2"),
    ]);
}

#[test]
fn decodes_calls() {
    assert_texts(&[
        (0x9400_0002 /* bl .+8 */, "BL +8"),
        (0x97FF_FFFF /* bl .-4 */, "BL -4"),
        (0xD61F_00A0 /* br x5 */, "BR X5"),
        (0xD63F_03C0 /* blr x30 */, "BLR X30"),
    ]);
}

#[test]
fn decodes_loads_and_stores() {
    assert_texts(&[
        (0xF940_0020 /* ldr x0, [x1] */, "LDR X0, [X1]"),
        (0xB940_0420 /* ldr w0, [x1, #4] */, "LDR W0, [X1, #4]"),
        (0xF900_07E0 /* str x0, [sp, #8] */, "STR X0, [SP, #8]"),
        (
            0x3940_0420, /* ldrb w0, [x1, #1] */
            "LDRB W0, [X1, #1]",
        ),
        (
            0x7940_0420, /* ldrh w0, [x1, #2] */
            "LDRH W0, [X1, #2]",
        ),
        (0x3980_0020 /* ldrsb x0, [x1] */, "LDRSB X0, [X1]"),
        (0x39C0_0020 /* ldrsb w0, [x1] */, "LDRSB W0, [X1]"),
        (0x7980_0020 /* ldrsh x0, [x1] */, "LDRSH X0, [X1]"),
        (
            0xB980_0420, /* ldrsw x0, [x1, #4] */
            "LDRSW X0, [X1, #4]",
        ),
        (0x7900_0020 /* strh w0, [x1] */, "STRH W0, [X1]"),
        (
            0xF85F_8020, /* ldur x0, [x1, #-8] */
            "LDUR X0, [X1, #-8]",
        ),
        (
            0xB800_3020, /* stur w0, [x1, #3] */
            "STUR W0, [X1, #3]",
        ),
        (0xF840_8420 /* ldr x0, [x1], #8 */, "LDR X0, [X1], #8"),
        (
            0xF81F_0FE0, /* str x0, [sp, #-16]! */
            "STR X0, [SP, #-16]!",
        ),
        (0xF862_6820 /* ldr x0, [x1, x2] */, "LDR X0, [X1, X2]"),
        (
            0xF862_7820, /* ldr x0, [x1, x2, lsl #3] */
            "LDR X0, [X1, X2, LSL #3]",
        ),
        (
            0xB822_D820, /* str w0, [x1, w2, sxtw #2] */
            "STR W0, [X1, W2, SXTW #2]",
        ),
        (
            0xA8C2_7BFD, /* ldp x29, x30, [sp], #32 */
            "LDP X29, X30, [SP], #32",
        ),
        (
            0xA9BE_7BFD, /* stp x29, x30, [sp, #-32]! */
            "STP X29, X30, [SP, #-32]!",
        ),
        (
            0x2941_0440, /* ldp w0, w1, [x2, #8] */
            "LDP W0, W1, [X2, #8]",
        ),
        (
            0x6940_0440, /* ldpsw x0, x1, [x2] */
            "LDPSW X0, X1, [X2]",
        ),
    ]);
}

#[test]
fn rejects_unpredictable_and_unsupported_accesses() {
    let words = [
        0xA940_0000,                                    // LDP X0, X0, [X0]: destinos iguais
        0xF840_8400,                                    // LDR X0, [X0], #8: a base é o destino
        0xF862_6820 /* ldr x0, [x1, x2] */ ^ (1 << 14), // `option` sem o bit 1
        0xF980_0020,                                    /* prfm pldl1keep, [x1] */
        0xF940_0020 /* ldr x0, [x1] */ | (1 << 23),     // `size` 3 com `opc` 3: reservado
        0xB940_0020 /* ldr w0, [x1] */ | (3 << 22),     // `size` 2 com `opc` 3: reservado
    ];
    for word in words {
        assert_eq!(decode(word), None, "{word:#010x}");
    }
}
