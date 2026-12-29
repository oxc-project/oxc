use std::{error::Error, fmt};

/// A violation of the content mapper contract, at the offset where it was found.
///
/// Offsets are in the encoding of the mapper's output.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MappingError {
    /// Mappings overlap, are not ordered, or extend past the end of the virtual text.
    Overlap { virtual_start: u32 },
    /// A span is outside the original text.
    OutOfBounds { original_start: u32 },
    /// A verbatim mapping's virtual and original texts differ.
    VerbatimMismatch { virtual_start: u32, original_start: u32 },
    /// An offset is inside a character.
    InvalidOffset { offset: u32 },
    /// Diagnostic directives overlap, are not ordered, or extend past the end of the virtual text.
    Directive { virtual_start: u32 },
}

impl fmt::Display for MappingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Overlap { virtual_start } => write!(
                f,
                "Content mapper mappings overlap or are out of order at virtual offset {virtual_start}"
            ),
            Self::OutOfBounds { original_start } => write!(
                f,
                "Content mapper span is outside the original text at original offset {original_start}"
            ),
            Self::VerbatimMismatch { virtual_start, original_start } => write!(
                f,
                "Content mapper verbatim mapping differs from the original text at virtual offset {virtual_start}, original offset {original_start}"
            ),
            Self::InvalidOffset { offset } => {
                write!(f, "Content mapper offset {offset} is inside a character")
            }
            Self::Directive { virtual_start } => write!(
                f,
                "Content mapper diagnostic directive is invalid at virtual offset {virtual_start}"
            ),
        }
    }
}

impl Error for MappingError {}
