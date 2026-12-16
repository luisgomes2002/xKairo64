use super::assert_texts;

#[test]
fn decodes_calls() {
    assert_texts(&[
        (0x9400_0002 /* bl .+8 */, "BL +8"),
        (0x97FF_FFFF /* bl .-4 */, "BL -4"),
        (0xD61F_00A0 /* br x5 */, "BR X5"),
        (0xD63F_03C0 /* blr x30 */, "BLR X30"),
    ]);
}
