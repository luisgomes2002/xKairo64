//! O programa pronto para carregar. Só dados: quem usa não precisa saber de que arquivo veio.

use std::ops::Range;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageKind {
    /// Sem cabeçalho: os bytes são as instruções.
    Raw,
    MachO,
}

/// Um trecho contínuo da memória do programa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Segment {
    pub address: u64,
    /// Tamanho na memória; o que passa de `data.len()` começa zerado.
    pub size: u64,
    pub data: Vec<u8>,
    pub write: bool,
    pub execute: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    pub kind: ImageKind,
    pub segments: Vec<Segment>,
    /// A primeira instrução.
    pub entry: u64,
    /// O valor inicial do `SP`.
    pub stack_top: u64,
    /// Onde estão as instruções, para a listagem.
    pub code: Range<u64>,
}
