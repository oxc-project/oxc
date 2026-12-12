use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

use oxc_allocator::Allocator;
use oxc_linter::{OsFileSystem, RuntimeFileSystem};
use oxc_parser::Source;
use oxc_span::SourceType;
use rustc_hash::FxHashSet;

/// Record successful writes across all lint passes in one CLI invocation.
#[derive(Clone)]
pub struct FixedFiles {
    cwd: Arc<Path>,
    paths: Arc<Mutex<Vec<PathBuf>>>,
}

impl FixedFiles {
    pub(super) fn new(cwd: &Path) -> Self {
        Self { cwd: cwd.into(), paths: Arc::default() }
    }

    pub(super) fn save(self, destination: &Path) -> io::Result<()> {
        // Deduplicate after all passes so workers only append paths under the lock.
        let paths = self.paths.lock().unwrap();
        let unique: FxHashSet<_> = paths.iter().collect();
        fs::write(destination, serde_json::to_vec(&unique)?)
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
        let reported_path = path.strip_prefix(&self.cwd).unwrap_or(path).to_path_buf();
        self.paths.lock().unwrap().push(reported_path);
        Ok(())
    }
}
