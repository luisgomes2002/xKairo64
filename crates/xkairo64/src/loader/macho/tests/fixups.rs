use super::builder::{BASE, Builder, SegmentSpec, command};
use super::*;

const DATA: u64 = BASE + 0x4000;
const DATA_IN_FILE: u64 = 0x900;
const BLOB_IN_FILE: u64 = 0xA00;
const PTR_64: u16 = 2;
const PTR_64_OFFSET: u16 = 6;

/// Um ponteiro ainda por corrigir; `next` é o passo, em grupos de 4 bytes.
fn pointer(target: u64, high8: u64, next: u64) -> u64 {
    target | high8 << 36 | next << 51
}

/// A tabela de correções: só o terceiro segmento (`__DATA`) tem uma página com ponteiros.
struct Table {
    segment_count: u32,
    page_size: u16,
    format: u16,
    segment_offset: u64,
    page_start: u16,
}

impl Table {
    fn new(format: u16) -> Self {
        Self {
            segment_count: 3,
            page_size: 0x1000,
            format,
            segment_offset: DATA - BASE,
            page_start: 0,
        }
    }

    fn bytes(&self) -> Vec<u8> {
        let mut blob = Vec::new();
        // Cabeçalho: só `starts_offset` importa.
        for value in [0_u32, 32, 0, 0, 0, 0, 0, 0] {
            blob.extend(value.to_le_bytes());
        }
        for value in [self.segment_count, 0, 0, 16] {
            blob.extend(value.to_le_bytes());
        }
        blob.extend(24_u32.to_le_bytes());
        blob.extend(self.page_size.to_le_bytes());
        blob.extend(self.format.to_le_bytes());
        blob.extend(self.segment_offset.to_le_bytes());
        blob.extend(0_u32.to_le_bytes());
        blob.extend(1_u16.to_le_bytes());
        blob.extend(self.page_start.to_le_bytes());
        blob
    }
}

fn with_fixups(table: Table, pointers: &[u64]) -> Builder {
    let mut builder = Builder::new();
    let mut data = SegmentSpec::new(DATA, 0x4000, 3);
    data.file_offset = DATA_IN_FILE;
    data.file_size = 0x100;
    builder.segments.push(data);
    let blob = table.bytes();
    let location = [BLOB_IN_FILE as u32, blob.len() as u32].map(u32::to_le_bytes);
    builder.extra.push(command(0x8000_0034, &location.concat()));
    let pointers = pointers.iter().flat_map(|value| value.to_le_bytes());
    builder.patches = vec![
        (DATA_IN_FILE, pointers.collect()),
        (BLOB_IN_FILE, blob),
        // O arquivo precisa cobrir o segmento de dados inteiro.
        (BLOB_IN_FILE + 0xFF, vec![0]),
    ];
    builder
}

/// Os dois primeiros ponteiros de `__DATA` depois de carregar.
fn loaded(table: Table, pointers: &[u64]) -> Result<[u64; 2], MachoError> {
    let image = parse(&with_fixups(table, pointers).build())?;
    let data = &image.segments[1].data;
    Ok([0, 8].map(|at| u64::from_le_bytes(data[at..at + 8].try_into().expect("8 bytes"))))
}

#[test]
fn rebases_a_chain_in_both_formats() {
    let chain = [pointer(BASE + 0x800, 0, 2), pointer(DATA, 0, 0)];
    let fixed = loaded(Table::new(PTR_64), &chain);
    assert_eq!(fixed, Ok([BASE + 0x800, DATA]));

    let chain = [pointer(0x800, 0, 2), pointer(0x4000, 0xAB, 0)];
    let fixed = loaded(Table::new(PTR_64_OFFSET), &chain);
    assert_eq!(fixed, Ok([BASE + 0x800, DATA | 0xAB << 56]));
}

#[test]
fn a_page_without_pointers_is_untouched() {
    let mut table = Table::new(PTR_64);
    table.page_start = 0xFFFF;
    assert_eq!(loaded(table, &[5, 7]), Ok([5, 7]));
}

#[test]
fn imports_are_refused() {
    let bind = 1 << 63;
    assert_eq!(loaded(Table::new(PTR_64), &[bind]), Err(MachoError::Bind));
}

#[test]
fn broken_chains() {
    // Sai do conteúdo do segmento, sai da página e anda menos que um ponteiro.
    let past_data = loaded(Table::new(PTR_64), &[pointer(0, 0, 63)]);
    assert_eq!(past_data, Err(MachoError::BadFixups));
    let mut small_page = Table::new(PTR_64);
    small_page.page_size = 16;
    let past_page = loaded(small_page, &[pointer(0, 0, 4)]);
    assert_eq!(past_page, Err(MachoError::BadFixups));
    let too_close = loaded(Table::new(PTR_64), &[pointer(0, 0, 1)]);
    assert_eq!(too_close, Err(MachoError::BadFixups));
}

#[test]
fn broken_tables() {
    let changes: [fn(&mut Table); 3] = [
        |table| table.segment_count = 9,
        |table| table.segment_offset = 0,
        |table| table.page_start = 0x8000,
    ];
    for change in changes {
        let mut table = Table::new(PTR_64);
        change(&mut table);
        assert_eq!(loaded(table, &[0]), Err(MachoError::BadFixups));
    }
    let other = loaded(Table::new(1), &[0]);
    assert_eq!(
        other,
        Err(MachoError::UnsupportedPointerFormat { format: 1 })
    );
}

#[test]
fn constant_data_ends_read_only() {
    let mut builder = with_fixups(Table::new(PTR_64), &[0]);
    let image = parse(&builder.build()).expect("Mach-O válido");
    assert!(image.segments[1].write);
    builder.segments[2].flags = 0x10;
    let image = parse(&builder.build()).expect("Mach-O válido");
    assert!(!image.segments[1].write);
}

/// O arquivo é hostil: nenhuma troca de bytes pode causar pânico.
#[test]
fn random_bytes_never_panic() {
    let chain = [pointer(BASE + 0x800, 0, 2), pointer(DATA, 0, 0)];
    let valid = with_fixups(Table::new(PTR_64), &chain).build();
    let mut seed = 0x9E37_79B9_7F4A_7C15_u64;
    let mut random = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    for round in 0..20_000 {
        let mut file = valid.clone();
        for _ in 0..1 + round % 8 {
            // Metade das trocas no cabeçalho e nos comandos, o resto em qualquer lugar.
            let limit = if random() & 1 == 0 { 0x200 } else { file.len() };
            let at = random() as usize % limit;
            file[at] = random() as u8;
        }
        let _ = parse(&file);
    }
}
