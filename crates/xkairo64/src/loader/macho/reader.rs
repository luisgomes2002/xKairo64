//! O único lugar que indexa o arquivo. Todo acesso é conferido, porque o arquivo é
//! tratado como hostil.

use super::MachoError;

/// Uma posição dentro do arquivo. Tipo próprio para não se confundir com um endereço do
/// programa emulado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct FileOffset(pub(super) u64);

#[derive(Debug, Clone, Copy)]
pub(super) struct Reader<'a> {
    bytes: &'a [u8],
}

impl<'a> Reader<'a> {
    pub(super) fn new(bytes: &'a [u8]) -> Self {
        Self { bytes }
    }

    pub(super) fn len(self) -> usize {
        self.bytes.len()
    }

    /// `len` bytes a partir de `start`.
    pub(super) fn slice(self, start: FileOffset, len: u64) -> Result<&'a [u8], MachoError> {
        let end = start.0.checked_add(len).ok_or(MachoError::Truncated)?;
        let range = usize::try_from(start.0).ok().zip(usize::try_from(end).ok());
        range
            .and_then(|(start, end)| self.bytes.get(start..end))
            .ok_or(MachoError::Truncated)
    }

    pub(super) fn u16_at(self, field: u64) -> Result<u16, MachoError> {
        let bytes = self.slice(FileOffset(field), 2)?;
        let array = bytes.try_into().map_err(|_| MachoError::Truncated)?;
        Ok(u16::from_le_bytes(array))
    }

    /// Um campo de 4 bytes da estrutura que começa no início deste leitor.
    pub(super) fn u32_at(self, field: u64) -> Result<u32, MachoError> {
        let bytes = self.slice(FileOffset(field), 4)?;
        let array = bytes.try_into().map_err(|_| MachoError::Truncated)?;
        Ok(u32::from_le_bytes(array))
    }

    pub(super) fn u64_at(self, field: u64) -> Result<u64, MachoError> {
        let bytes = self.slice(FileOffset(field), 8)?;
        let array = bytes.try_into().map_err(|_| MachoError::Truncated)?;
        Ok(u64::from_le_bytes(array))
    }
}
