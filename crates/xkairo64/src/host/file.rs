//! Leitura do programa a emular.

use std::fmt;
use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use crate::machine::MAX_PROGRAM_SIZE;

#[derive(Debug, PartialEq, Eq)]
pub enum LoadError {
    Read { path: PathBuf, reason: String },
    Empty { path: PathBuf },
    TooLarge { path: PathBuf },
    BadSize { path: PathBuf, size: usize },
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoadError::Read { path, reason } => {
                write!(f, "não foi possível ler {}: {reason}", path.display())
            }
            LoadError::Empty { path } => write!(f, "{}: arquivo vazio", path.display()),
            LoadError::TooLarge { path } => {
                let path = path.display();
                write!(f, "{path}: maior que {MAX_PROGRAM_SIZE} bytes")
            }
            LoadError::BadSize { path, size } => {
                let path = path.display();
                write!(f, "{path}: {size} bytes, não é múltiplo de 4")
            }
        }
    }
}

impl std::error::Error for LoadError {}

/// Lê um programa e confere o tamanho.
pub fn load_program(path: &Path) -> Result<Vec<u8>, LoadError> {
    let path_buf = || path.to_path_buf();
    let bytes = read_capped(path).map_err(|error| LoadError::Read {
        path: path_buf(),
        reason: error.to_string(),
    })?;
    if bytes.is_empty() {
        return Err(LoadError::Empty { path: path_buf() });
    }
    if bytes.len() > MAX_PROGRAM_SIZE {
        return Err(LoadError::TooLarge { path: path_buf() });
    }
    if !bytes.len().is_multiple_of(4) {
        return Err(LoadError::BadSize {
            path: path_buf(),
            size: bytes.len(),
        });
    }
    Ok(bytes)
}

// Lê um byte além do máximo, o bastante para recusar sem confiar no tamanho informado.
fn read_capped(path: &Path) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    let limit = MAX_PROGRAM_SIZE as u64 + 1;
    File::open(path)?.take(limit).read_to_end(&mut bytes)?;
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    // Cada teste usa o próprio arquivo, para não depender da ordem.
    fn load(name: &str, contents: &[u8]) -> Result<Vec<u8>, LoadError> {
        let file = std::env::temp_dir().join(format!("xkairo64-{}-{name}", std::process::id()));
        fs::write(&file, contents).expect("gravar o arquivo de teste");
        let result = load_program(&file);
        fs::remove_file(&file).expect("apagar o arquivo de teste");
        result
    }

    #[test]
    fn accepts_valid_file() {
        assert_eq!(load("valid", &[1, 2, 3, 4]), Ok(vec![1, 2, 3, 4]));
    }

    #[test]
    fn accepts_maximum_size() {
        let program = load("maximum", &vec![0; MAX_PROGRAM_SIZE]);
        assert_eq!(program.map(|bytes| bytes.len()), Ok(MAX_PROGRAM_SIZE));
    }

    #[test]
    fn rejects_empty_file() {
        assert!(matches!(load("empty", &[]), Err(LoadError::Empty { .. })));
    }

    #[test]
    fn rejects_bad_size() {
        let error = load("odd", &[1, 2, 3]);
        assert!(matches!(error, Err(LoadError::BadSize { size: 3, .. })));
    }

    #[test]
    fn rejects_too_large() {
        let error = load("large", &vec![0; MAX_PROGRAM_SIZE + 4]);
        assert!(matches!(error, Err(LoadError::TooLarge { .. })));
    }

    #[test]
    fn reports_missing_file() {
        let error = load_program(Path::new("nao-existe.bin"));
        let message = error.err().map(|error| error.to_string());
        let expected = "não foi possível ler nao-existe.bin: ";
        assert!(message.is_some_and(|message| message.starts_with(expected)));
    }
}
