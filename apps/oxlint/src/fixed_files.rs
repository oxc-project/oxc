use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

use oxc_allocator::Allocator;
use oxc_linter::{OsFileSystem, RuntimeFileSystem};
use oxc_parser::Source;
use oxc_span::SourceType;

/// Record successful writes across all lint passes in one CLI invocation.
#[derive(Clone, Default)]
pub struct FixedFiles(Arc<Mutex<Vec<PathBuf>>>);

impl FixedFiles {
    pub(super) fn save(self, destination: &Path) -> io::Result<()> {
        // Workers finish in any order. More than one pass can fix the same file.
        let mut paths = self.0.lock().unwrap();
        paths.sort_unstable();
        paths.dedup();
        fs::write(destination, serde_json::to_vec(&*paths)?)
    }
}

impl RuntimeFileSystem for FixedFiles {
    fn read_source<'a>(
        &self,
        path: &Path,
        source_type: SourceType,
        allocator: &'a Allocator,
    ) -> io::Result<Source<'a>> {
        OsFileSystem.read_source(path, source_type, allocator)
    }

    fn write_file(&self, path: &Path, content: &str) -> io::Result<()> {
        OsFileSystem.write_file(path, content)?;
        self.0.lock().unwrap().push(path.to_path_buf());
        Ok(())
    }
}
