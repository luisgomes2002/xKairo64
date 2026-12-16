//! Um trecho de memória mapeada e a busca de qual deles atende um acesso.

use std::ops::Range;

use crate::loader::Segment;

/// Um trecho contínuo de memória que começa em `address`.
#[derive(Debug)]
pub(super) struct Region {
    pub(super) address: u64,
    pub(super) data: Vec<u8>,
    pub(super) write: bool,
    pub(super) execute: bool,
}

impl From<&Segment> for Region {
    fn from(segment: &Segment) -> Self {
        let mut data = segment.data.clone();
        // O carregador limita o tamanho; o que passa do que veio no arquivo começa zerado.
        data.resize(segment.size as usize, 0);
        Self {
            address: segment.address,
            data,
            write: segment.write,
            execute: segment.execute,
        }
    }
}

/// Procura a região que contém **inteiro** o acesso de `len` bytes em `address`.
///
/// Devolve a posição dela na lista e o intervalo de índices dentro de `data`. Um acesso
/// que começa numa região e termina em outra não vale. O endereço vem do programa
/// emulado: nenhum valor pode estourar a conta nem causar pânico.
pub(super) fn find(regions: &[Region], address: u64, len: usize) -> Option<(usize, Range<usize>)> {
    // `find_map` para na primeira região em que `range` devolve `Some`.
    regions.iter().enumerate().find_map(|(index, region)| {
        let range = range(region.address, region.data.len(), address, len)?;
        Some((index, range))
    })
}

// Os índices de um acesso que cabe inteiro na região. As contas são conferidas: um
// endereço qualquer vira `None`, sem estouro.
fn range(base: u64, region_len: usize, address: u64, len: usize) -> Option<Range<usize>> {
    let start = usize::try_from(address.checked_sub(base)?).ok()?;
    let end = start.checked_add(len)?;
    (end <= region_len).then_some(start..end)
}
