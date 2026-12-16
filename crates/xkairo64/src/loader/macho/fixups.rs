//! *Chained fixups*: os ponteiros gravados no arquivo formam uma lista, cada um dizendo
//! onde está o próximo, e só viram endereços ao carregar.

use super::MachoError;
use super::reader::Reader;
use crate::loader::Segment;

/// `DYLD_CHAINED_PTR_64`: o alvo é um endereço.
const PTR_64: u16 = 2;
/// `DYLD_CHAINED_PTR_64_OFFSET`: o alvo é contado a partir da base da imagem.
const PTR_64_OFFSET: u16 = 6;
const NO_POINTERS: u16 = 0xFFFF;
const MULTIPLE_STARTS: u16 = 0x8000;

/// Como os ponteiros de um segmento estão organizados.
struct Starts {
    page_size: u16,
    format: u16,
    segment_offset: u64,
    page_count: u16,
    /// Onde começa, na tabela, a lista do primeiro ponteiro de cada página.
    page_starts: u64,
}

impl Starts {
    fn parse(table: Reader, at: u64) -> Result<Self, MachoError> {
        Ok(Self {
            page_size: table.u16_at(at + 4)?,
            format: table.u16_at(at + 6)?,
            segment_offset: table.u64_at(at + 8)?,
            page_count: table.u16_at(at + 20)?,
            page_starts: at + 22,
        })
    }
}

/// `addresses` traz o endereço de cada `LC_SEGMENT_64`, na ordem do arquivo, que é como a
/// tabela se refere a eles.
pub(super) fn apply(
    segments: &mut [Segment],
    addresses: &[u64],
    data: &[u8],
    image_base: u64,
) -> Result<(), MachoError> {
    let table = Reader::new(data);
    let image_starts = u64::from(table.u32_at(4)?);
    let count = table.u32_at(image_starts)? as usize;
    if count > addresses.len() {
        return Err(MachoError::BadFixups);
    }
    for (index, &address) in addresses.iter().take(count).enumerate() {
        let offset = table.u32_at(image_starts + 4 + 4 * index as u64)?;
        if offset == 0 {
            continue;
        }
        let starts = Starts::parse(table, image_starts + u64::from(offset))?;
        // A tabela tem de falar do próprio segmento, para nada ser corrigido duas vezes.
        if address.checked_sub(image_base) != Some(starts.segment_offset) {
            return Err(MachoError::BadFixups);
        }
        let segment = segments
            .iter_mut()
            .find(|segment| segment.address == address)
            .ok_or(MachoError::BadFixups)?;
        fix_segment(&mut segment.data, table, &starts, image_base)?;
    }
    Ok(())
}

fn fix_segment(
    data: &mut [u8],
    table: Reader,
    starts: &Starts,
    image_base: u64,
) -> Result<(), MachoError> {
    if starts.format != PTR_64 && starts.format != PTR_64_OFFSET {
        return Err(MachoError::UnsupportedPointerFormat {
            format: starts.format,
        });
    }
    let base = if starts.format == PTR_64_OFFSET {
        image_base
    } else {
        0
    };
    let page_size = usize::from(starts.page_size);
    for page in 0..starts.page_count {
        let first = table.u16_at(starts.page_starts + 2 * u64::from(page))?;
        if first == NO_POINTERS {
            continue;
        }
        if first & MULTIPLE_STARTS != 0 {
            return Err(MachoError::BadFixups);
        }
        // A lista não pode sair da própria página nem do que o arquivo trouxe.
        let start = usize::from(page) * page_size;
        let end = data.len().min(start + page_size);
        let bytes = data.get_mut(start..end).ok_or(MachoError::BadFixups)?;
        fix_chain(bytes, usize::from(first), base)?;
    }
    Ok(())
}

fn fix_chain(page: &mut [u8], mut at: usize, base: u64) -> Result<(), MachoError> {
    loop {
        let bytes = page.get_mut(at..at + 8).ok_or(MachoError::BadFixups)?;
        let raw = u64::from_le_bytes((&*bytes).try_into().map_err(|_| MachoError::BadFixups)?);
        // Bit 63: o valor viria de uma biblioteca.
        if raw >> 63 != 0 {
            return Err(MachoError::Bind);
        }
        let target = raw & 0xF_FFFF_FFFF;
        let high8 = (raw >> 36) & 0xFF;
        // `base` cabe em 33 bits e `target` em 36: a soma não estoura.
        bytes.copy_from_slice(&((base + target) | high8 << 56).to_le_bytes());
        let next = 4 * ((raw >> 51) & 0xFFF) as usize;
        match next {
            0 => return Ok(()),
            // O próximo ponteiro não pode sobrepor este.
            4 => return Err(MachoError::BadFixups),
            _ => at += next,
        }
    }
}
