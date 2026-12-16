use std::fs;
use std::path::Path;

use super::raw::{LOAD_ADDRESS, STACK_TOP};
use super::*;

#[test]
fn raw_program_becomes_one_code_segment() {
    let image = load(vec![1, 2, 3, 4]).expect("programa válido");
    assert_eq!(image.kind, ImageKind::Raw);
    assert_eq!((image.entry, image.stack_top), (LOAD_ADDRESS, STACK_TOP));
    assert_eq!(image.code, LOAD_ADDRESS..LOAD_ADDRESS + 4);
    let segment = Segment {
        address: LOAD_ADDRESS,
        size: 4,
        data: vec![1, 2, 3, 4],
        write: false,
        execute: true,
    };
    assert_eq!(image.segments, [segment]);
}

#[test]
fn rejects_bad_size() {
    assert_eq!(load(vec![1, 2, 3]), Err(FormatError::BadSize { size: 3 }));
}

#[test]
fn other_formats_are_never_run_as_raw() {
    let magics: [[u8; 4]; 6] = [
        0xFEED_FACF_u32.to_le_bytes(),
        0xFEED_FACE_u32.to_le_bytes(),
        0xFEED_FACF_u32.to_be_bytes(),
        0xFEED_FACE_u32.to_be_bytes(),
        [0xCA, 0xFE, 0xBA, 0xBE],
        [0xCA, 0xFE, 0xBA, 0xBF],
    ];
    for magic in magics {
        let result = load(magic.to_vec());
        assert!(
            matches!(result, Err(FormatError::Unsupported(_))),
            "{magic:02x?}: {result:?}"
        );
    }
}

#[test]
fn load_file_names_the_file_in_the_error() {
    let file = std::env::temp_dir().join(format!("xkairo64-{}-loader", std::process::id()));
    fs::write(&file, [1, 2, 3]).expect("gravar o arquivo de teste");
    let message = load_file(&file)
        .map(|_| ())
        .map_err(|error| error.to_string());
    fs::remove_file(&file).expect("apagar o arquivo de teste");
    let expected = format!("{}: 3 bytes, not a multiple of 4", file.display());
    assert_eq!(message, Err(expected));

    let missing = load_file(Path::new("nao-existe.bin")).map(|_| ());
    let message = missing.map_err(|error| error.to_string());
    assert!(message.is_err_and(|text| text.starts_with("cannot read nao-existe.bin: ")));
}
