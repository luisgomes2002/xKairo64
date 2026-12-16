use super::{assert_texts, decode};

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

#[test]
fn decodes_literal_loads() {
    assert_texts(&[
        (0x5801_FF41 /* ldr x1, .+0x3fe8 */, "LDR X1, +16360"),
        (0x18FF_FFE0 /* ldr w0, .-4 */, "LDR W0, -4"),
        (0x9800_0042 /* ldrsw x2, .+8 */, "LDRSW X2, +8"),
    ]);
}

#[test]
fn rejects_unsupported_literal_loads() {
    for word in [
        0xD800_0040, /* prfm pldl1keep, .+8 */
        0x1C00_0040, /* ldr s0, .+8 */
    ] {
        assert_eq!(decode(word), None, "{word:#010x}");
    }
}
