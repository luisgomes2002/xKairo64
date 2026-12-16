//! Ajudas dos testes do decodificador e os casos que misturam áreas.
//! As palavras destes módulos foram conferidas com o `aarch64-linux-gnu-as`.

mod branch;
mod data;
mod memory;
mod system;

use super::*;

fn text(word: u32) -> Option<String> {
    decode(word).map(|instruction| instruction.to_string())
}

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
