use super::{assert_texts, decode};
use crate::decode::Width;
use crate::decode::bitmask::decode_bit_mask;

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
