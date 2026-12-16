use super::*;

fn memory() -> Memory {
    Memory::new(0x10000, vec![1, 2, 3, 4, 5, 6, 7, 8])
}

#[test]
fn stack_keeps_what_was_written() {
    let mut memory = memory();
    for size in [1, 2, 4, 8] {
        // Endereço não alinhado de propósito.
        let address = STACK_TOP - 27;
        let data = [0xAB; 8];
        assert_eq!(memory.write(address, &data[..size]), Ok(()));
        let mut out = [0; 8];
        assert_eq!(memory.read(address, &mut out[..size]), Ok(()));
        assert_eq!(out[..size], data[..size]);
    }
}

#[test]
fn rejects_accesses_outside_the_regions() {
    let mut memory = memory();
    let bottom = STACK_TOP - STACK_SIZE as u64;
    for address in [0, u64::MAX - 3, STACK_TOP - 4, bottom - 1, 0x10004] {
        let mut out = [0; 8];
        assert_eq!(memory.read(address, &mut out), Err(AccessFault::Unmapped));
        assert_eq!(memory.write(address, &out), Err(AccessFault::Unmapped));
    }
}

#[test]
fn program_is_read_only() {
    let mut memory = memory();
    assert_eq!(memory.write(0x10000, &[0]), Err(AccessFault::ReadOnly));
    let mut out = [0; 2];
    assert_eq!(memory.read(0x10001, &mut out), Ok(()));
    assert_eq!(out, [2, 3]);
}

#[test]
fn partial_write_changes_nothing() {
    let mut memory = memory();
    assert!(memory.write(STACK_TOP - 4, &[9; 8]).is_err());
    let mut out = [0; 4];
    assert_eq!(memory.read(STACK_TOP - 4, &mut out), Ok(()));
    assert_eq!(out, [0; 4]);
}
