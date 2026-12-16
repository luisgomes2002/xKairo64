//! O que o programa escreveu, na ordem, separado por saída.

/// Impede que um programa encha a memória do computador escrevendo sem parar.
pub const OUTPUT_LIMIT: usize = 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stream {
    Out,
    Err,
}

/// Bytes seguidos do mesmo fluxo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chunk {
    pub stream: Stream,
    pub bytes: Vec<u8>,
}

#[derive(Debug, Default)]
pub struct Output {
    chunks: Vec<Chunk>,
    len: usize,
}

impl Output {
    pub fn chunks(&self) -> &[Chunk] {
        &self.chunks
    }

    /// Quantos bytes ainda cabem.
    pub(super) fn remaining(&self) -> usize {
        OUTPUT_LIMIT - self.len
    }

    pub(super) fn push(&mut self, stream: Stream, bytes: Vec<u8>) {
        self.len += bytes.len();
        match self.chunks.last_mut() {
            Some(last) if last.stream == stream => last.bytes.extend(bytes),
            _ => self.chunks.push(Chunk { stream, bytes }),
        }
    }
}
