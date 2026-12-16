use super::{assert_texts, decode};

#[test]
fn decodes_system_instructions() {
    assert_texts(&[
        (0xD400_1001 /* svc #0x80 */, "SVC #128"),
        (0xD420_0020 /* brk #1 */, "BRK #1"),
        (0xD43F_FFE0 /* brk #0xffff */, "BRK #65535"),
    ]);
}

#[test]
fn rejects_other_service_calls() {
    // No iOS só o `SVC #0x80` chama o sistema.
    assert_eq!(decode(0xD400_0001 /* svc #0 */), None);
}
