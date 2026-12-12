use std::{io, path::Path};

use oxc_allocator::Allocator;
use oxc_linter::RuntimeFileSystem;
use oxc_parser::Source;
use oxc_span::SourceType;

/// File system for linting 1 file in the language server.
///
/// It provides the text of that file from memory, because the text in the editor
/// may differ from the file on disk. All other files are read from disk.
pub struct LspFileSystem<'s> {
    /// Path of the file being linted.
    path: &'s Path,
    /// Text of the file being linted.
    source_text: &'s str,
}

impl<'s> LspFileSystem<'s> {
    /// Create an [`LspFileSystem`] for linting the file at `path`, whose text is `source_text`.
    pub fn new(path: &'s Path, source_text: &'s str) -> Self {
        Self { path, source_text }
    }
}

impl RuntimeFileSystem for LspFileSystem<'_> {
    /// Read the file at `path` into `allocator`, as a [`Source`].
    ///
    /// The file being linted is copied from memory. Other files are read from disk.
    fn read_source<'a>(
        &self,
        path: &Path,
        source_type: SourceType,
        allocator: &'a Allocator,
    ) -> io::Result<Source<'a>> {
        if path == self.path {
            Ok(Source::from_str(self.source_text, source_type, allocator))
        } else {
            Source::read_from_file_with_source_type(path, source_type, allocator)
        }
    }

    fn write_file(&self, _path: &Path, _content: &str) -> Result<(), std::io::Error> {
        panic!("writing file should not be allowed in Language Server");
    }
}
