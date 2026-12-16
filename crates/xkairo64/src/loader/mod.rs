//! Carregadores: transformam os bytes de um arquivo em uma `Image`.

mod image;
pub mod macho;
pub mod raw;

use std::fmt;
use std::path::{Path, PathBuf};

pub use image::{Image, ImageKind, Segment};

use crate::host::file::{FileError, read_program};
use macho::MachoError;

/// Por que os bytes não viram um programa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatError {
    BadSize {
        size: usize,
    },
    /// Um formato reconhecido que o emulador não carrega.
    Unsupported(&'static str),
    Macho(MachoError),
}

impl fmt::Display for FormatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            FormatError::BadSize { size } => write!(f, "{size} bytes, not a multiple of 4"),
            FormatError::Unsupported(format) => write!(f, "{format} is not supported"),
            FormatError::Macho(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for FormatError {}

#[derive(Debug, PartialEq, Eq)]
pub enum LoadError {
    File(FileError),
    Format { path: PathBuf, error: FormatError },
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoadError::File(error) => error.fmt(f),
            LoadError::Format { path, error } => write!(f, "{}: {error}", path.display()),
        }
    }
}

impl std::error::Error for LoadError {}

/// Escolhe o carregador pelos primeiros bytes.
pub fn load(bytes: Vec<u8>) -> Result<Image, FormatError> {
    if bytes.starts_with(&macho::MAGIC) {
        return macho::parse(&bytes).map_err(FormatError::Macho);
    }
    if let Some(format) = unsupported_format(&bytes) {
        return Err(FormatError::Unsupported(format));
    }
    raw::load(bytes)
}

pub fn load_file(path: &Path) -> Result<Image, LoadError> {
    let bytes = read_program(path).map_err(LoadError::File)?;
    load(bytes).map_err(|error| LoadError::Format {
        path: path.to_path_buf(),
        error,
    })
}

// Um arquivo com cabeçalho conhecido não pode ser executado como se fosse só instruções.
fn unsupported_format(bytes: &[u8]) -> Option<&'static str> {
    match bytes.first_chunk::<4>()? {
        [0xCE, 0xFA, 0xED, 0xFE] => Some("32-bit Mach-O"),
        [0xFE, 0xED, 0xFA, 0xCE | 0xCF] => Some("big-endian Mach-O"),
        [0xCA, 0xFE, 0xBA, 0xBE | 0xBF] => Some("universal (fat) binary"),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
