use super::region::{Region, find};
use super::*;
use crate::loader::raw::{self, STACK_TOP};
use crate::loader::{Image, ImageKind, Segment};

fn memory() -> Memory {
    let image = raw::load(vec![1, 2, 3, 4, 5, 6, 7, 8]).expect("programa válido");
    Memory::new(&image)
}

/// Um segmento de código de 8 bytes e um de dados, menor no arquivo que na memória.
fn segments() -> Memory {
    let segment = |address, data, write, execute| Segment {
        address,
        size: 8,
        data,
        write,
        execute,
    };
    Memory::new(&Image {
        kind: ImageKind::MachO,
        segments: vec![
            segment(0x10000, vec![0; 8], false, true),
            segment(0x10008, vec![1, 2], true, false),
        ],
        entry: 0x10000,
        stack_top: STACK_TOP,
        code: 0x10000..0x10008,
    })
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

/// Duas regiões vizinhas em `0x10000` e uma separada em `0x20000`.
fn regions() -> Vec<Region> {
    [(0x10000, 8), (0x10008, 8), (0x20000, 16)]
        .map(|(address, size)| Region {
            address,
            data: vec![0; size],
            write: false,
            execute: false,
        })
        .into()
}

#[test]
fn finds_the_region_that_holds_the_access() {
    let regions = regions();
    assert_eq!(find(&regions, 0x10000, 4), Some((0, 0..4)));
    assert_eq!(find(&regions, 0x10008, 8), Some((1, 0..8)));
    assert_eq!(find(&regions, 0x2000F, 1), Some((2, 15..16)));
}

#[test]
fn finds_nothing_outside_the_regions() {
    let regions = regions();
    for address in [0, 0xFFFF, 0x10010, 0x1FFFF, 0x2000C, u64::MAX - 3] {
        assert_eq!(find(&regions, address, 8), None, "{address:#x}");
    }
    assert_eq!(find(&regions, 0x20000, usize::MAX), None);
    assert_eq!(find(&[], 0x10000, 1), None);
}

#[test]
fn does_not_join_neighbours() {
    assert_eq!(find(&regions(), 0x10004, 8), None);
}

#[test]
fn zero_fill() {
    let mut out = [0xFF; 8];
    assert_eq!(segments().read(0x10008, &mut out), Ok(()));
    assert_eq!(out, [1, 2, 0, 0, 0, 0, 0, 0]);
}

#[test]
fn write_respects_permission() {
    let mut memory = segments();
    assert_eq!(memory.write(0x10000, &[9]), Err(AccessFault::ReadOnly));
    assert_eq!(memory.write(0x10008, &[9]), Ok(()));
}

#[test]
fn fetch_needs_execute() {
    let memory = segments();
    assert!(memory.fetch(0x10000).is_ok());
    for address in [0x10008, STACK_TOP - 16] {
        assert_eq!(
            memory.fetch(address),
            Err(EmuError::PcOutOfBounds { address })
        );
    }
}

#[test]
fn access_across_segments_fails() {
    let mut out = [0; 8];
    assert_eq!(
        segments().read(0x10004, &mut out),
        Err(AccessFault::Unmapped)
    );
}
