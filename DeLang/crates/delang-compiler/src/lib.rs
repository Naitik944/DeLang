pub mod ast;
pub mod codegen;
pub mod driver;
pub mod lexer;
pub mod parser;
pub mod semantic;

use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum DeLangError {
    #[error("source file must use the .dela extension")]
    InvalidExtension,
    #[error("could not read source file: {0}")]
    Io(#[from] std::io::Error),
}

/// Performs the initial prototype check: validates the extension and reads the file.
///
/// This is not yet a parser or semantic checker.
pub fn check_source_file(path: &Path) -> Result<(), DeLangError> {
    if path.extension().and_then(|ext| ext.to_str()) != Some("dela") {
        return Err(DeLangError::InvalidExtension);
    }

    let _source = std::fs::read_to_string(path)?;
    Ok(())
}
