use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

use oxc_allocator::Allocator;
use oxc_linter::{OsFileSystem, RuntimeFileSystem};
use oxc_parser::Source;
use oxc_span::SourceType;
use rayon::slice::ParallelSliceMut;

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
        // Workers finish in any order. More than one pass can fix the same file.
        let mut paths = self.paths.lock().unwrap();
        paths.par_sort_unstable();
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
        let reported_path = path.strip_prefix(&self.cwd).unwrap_or(path).to_path_buf();
        self.paths.lock().unwrap().push(reported_path);
        Ok(())
    }
}
