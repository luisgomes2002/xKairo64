mod builder;
mod fixups;

use builder::{BASE, Builder, CODE_OFFSET, SegmentSpec, command};

use super::*;
use crate::loader::{self, ImageKind};

/// Aplica uma mudança ao arquivo válido e devolve o erro que ela causa.
fn error_of(change: impl FnOnce(&mut Builder)) -> MachoError {
    let mut builder = Builder::new();
    change(&mut builder);
    parse(&builder.build()).expect_err("o arquivo devia ser recusado")
}

fn extra(number: u32, body: &[u8]) -> impl FnOnce(&mut Builder) {
    let added = command(number, body);
    move |builder| builder.extra.push(added)
}

#[test]
fn minimal_executable_loads() {
    let image = loader::load(Builder::new().build()).expect("Mach-O válido");
    assert_eq!(image.kind, ImageKind::MachO);
    assert_eq!(image.entry, BASE + CODE_OFFSET);
    assert_eq!(image.code, BASE + CODE_OFFSET..BASE + CODE_OFFSET + 4);
    assert_eq!(image.stack_top, 0x1_7000_0000);
    // O `__PAGEZERO` não é mapeado.
    assert_eq!(image.segments.len(), 1);
    let text = &image.segments[0];
    assert_eq!((text.address, text.size), (BASE, 0x4000));
    assert!(text.execute && !text.write);
}

#[test]
fn without_a_text_section_the_code_is_the_entry_segment() {
    let mut builder = Builder::new();
    builder.text().sections.clear();
    let image = parse(&builder.build()).expect("Mach-O válido");
    assert_eq!(image.code, BASE..BASE + 0x4000);
}

#[test]
fn truncated_files() {
    let file = Builder::new().build();
    for len in [4, 16, 31, 40, 100] {
        assert_eq!(parse(&file[..len]), Err(MachoError::Truncated), "{len}");
    }
}

#[test]
fn other_architectures_and_types() {
    let cpu = error_of(|file| file.cpu_type = 0x0100_0007);
    assert_eq!(
        cpu,
        MachoError::UnsupportedCpu {
            cpu_type: 0x0100_0007
        }
    );
    assert_eq!(error_of(|file| file.cpu_subtype = 2), MachoError::Arm64e);
    // O byte de cima do subtipo são marcas, não o tipo.
    let mut marked = Builder::new();
    marked.cpu_subtype = 0x8000_0000;
    assert!(parse(&marked.build()).is_ok());
    let object = error_of(|file| file.file_type = 6);
    assert_eq!(object, MachoError::NotExecutable { file_type: 6 });
}

#[test]
fn needs_of_a_system_are_refused() {
    for number in [0xC, 0x20, 0x8000_0018, 0x8000_001F, 0x8000_0023] {
        let error = error_of(extra(number, &[0; 16]));
        assert_eq!(error, MachoError::DynamicLibrary, "{number:#x}");
    }
    for number in [0x22, 0x8000_0022] {
        let error = error_of(extra(number, &[0; 40]));
        assert_eq!(error, MachoError::OldFixups, "{number:#x}");
    }
    let encrypted = [0, 0, 1_u32].map(u32::to_le_bytes).concat();
    let error = error_of(extra(0x2C, &[&encrypted[..], &[0; 4]].concat()));
    assert_eq!(error, MachoError::Encrypted);
    let unknown = error_of(extra(0x8000_0099, &[0; 8]));
    assert_eq!(
        unknown,
        MachoError::UnknownCommand {
            number: 0x8000_0099
        }
    );
}

#[test]
fn informative_commands_are_ignored() {
    let mut builder = Builder::new();
    // UUID, árvore de exportações, `rpath`, dyld e cifra desligada.
    for number in [0x1B, 0x8000_0033, 0x8000_001C, 0xE, 0x2C] {
        builder.extra.push(command(number, &[0; 16]));
    }
    assert!(parse(&builder.build()).is_ok());
}

#[test]
fn bad_command_sizes() {
    for size in [0_u32, 4, 12, 0x10_0000] {
        let mut file = Builder::new().build();
        // O `cmdsize` do primeiro comando.
        file[36..40].copy_from_slice(&size.to_le_bytes());
        assert_eq!(parse(&file), Err(MachoError::BadCommand), "{size}");
    }
}

/// Uma mudança no `__TEXT` e o erro que ela deve causar.
type SegmentCase = (fn(&mut SegmentSpec), MachoError);

#[test]
fn bad_segments() {
    let cases: [SegmentCase; 8] = [
        (
            |text| text.file_size = text.size + 1,
            MachoError::BadSegment,
        ),
        (|text| text.file_offset = 0x100, MachoError::Truncated),
        (|text| text.file_offset = u64::MAX, MachoError::Truncated),
        (|text| text.address = BASE - 0x4000, MachoError::BadSegment),
        (|text| text.size = 0x1000_0001, MachoError::BadSegment),
        (|text| text.address = u64::MAX - 8, MachoError::BadSegment),
        (
            |text| text.section_count = Some(1000),
            MachoError::BadCommand,
        ),
        (
            |text| text.sections[0].1 = BASE + 0x4000,
            MachoError::BadSegment,
        ),
    ];
    for (index, (change, expected)) in cases.into_iter().enumerate() {
        assert_eq!(error_of(|file| change(file.text())), expected, "{index}");
    }
}

#[test]
fn overlapping_and_too_many_segments() {
    let overlap = error_of(|file| {
        file.segments
            .push(SegmentSpec::new(BASE + 0x1000, 0x1000, 3));
    });
    assert_eq!(overlap, MachoError::Overlap);

    let many = error_of(|file| {
        for index in 0..16 {
            let address = BASE + 0x1_0000 * (index + 1);
            file.segments.push(SegmentSpec::new(address, 16, 3));
        }
    });
    assert_eq!(many, MachoError::TooManySegments);
}

#[test]
fn entry_problems() {
    assert_eq!(error_of(|file| file.entry = None), MachoError::NoEntry);
    for entry in [0, CODE_OFFSET + 4, CODE_OFFSET + 2, u64::MAX] {
        let error = error_of(|file| file.entry = Some(entry));
        assert_eq!(error, MachoError::BadEntry, "{entry:#x}");
    }
    // Sem um segmento que comece o arquivo, não há de onde contar a entrada.
    let error = error_of(|file| {
        file.text().file_size = 0;
    });
    assert_eq!(error, MachoError::BadEntry);
}

#[test]
fn errors_say_what_is_accepted() {
    let cpu = MachoError::UnsupportedCpu { cpu_type: 7 };
    assert_eq!(
        cpu.to_string(),
        "CPU type 0x00000007 is not supported (only arm64)"
    );
    assert_eq!(
        MachoError::DynamicLibrary.to_string(),
        "dynamic libraries are not supported yet"
    );
}
