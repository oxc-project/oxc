use std::{
    borrow::Cow,
    ffi::OsStr,
    fmt::Display,
    fs,
    hash::{BuildHasherDefault, Hash, Hasher},
    mem::take,
    path::{Path, PathBuf},
    sync::{Arc, atomic::Ordering, mpsc},
};

use indexmap::IndexSet;
use rayon::{
    Scope,
    iter::IntoParallelRefIterator,
    prelude::{ParallelIterator, ParallelSliceMut},
};
use rustc_hash::{FxBuildHasher, FxHashMap, FxHashSet, FxHasher};
use self_cell::self_cell;
use smallvec::SmallVec;

use oxc_allocator::{Allocator, AllocatorGuard, AllocatorPool, ArenaBox};
use oxc_diagnostics::{DiagnosticSender, DiagnosticService, Error, OxcDiagnostic};
use oxc_parser::{ParseOptions, Source, Token, config::RuntimeParserConfig};
use oxc_resolver::Resolver;
use oxc_semantic::{Semantic, SemanticBuilder};
use oxc_span::{SourceType, VALID_EXTENSIONS};
use oxc_str::CompactStr;

use crate::{
    DirectivesStore, Fixer, Linter, Message, PossibleFixes, RuleTimingStore,
    context::{ContextSubHost, ContextSubHostOptions},
    loader::{JavaScriptSource, LINT_PARTIAL_LOADER_EXTENSIONS, PartialLoader},
    module_graph_scc::{ImportGraphGroup, ImportGraphRun, cyclic_components},
    module_record::ModuleRecord,
    suppression::DiffManager,
};

use super::LintServiceOptions;

type ModulesByPath =
    papaya::HashMap<Arc<OsStr>, SmallVec<[Arc<ModuleRecord>; 1]>, BuildHasherDefault<FxHasher>>;

/// A module path compared as a [`Path`], so one file under two spellings is caught.
struct NodePath(Arc<OsStr>);

impl PartialEq for NodePath {
    fn eq(&self, other: &Self) -> bool {
        Path::new(&self.0) == Path::new(&other.0)
    }
}

impl Eq for NodePath {}

impl Hash for NodePath {
    fn hash<H: Hasher>(&self, state: &mut H) {
        Path::new(&self.0).hash(state);
    }
}

/// Import-graph SCC labeling in one run of [`Runtime::resolve_modules`].
#[derive(Default)]
struct ImportGraphState {
    run: Arc<ImportGraphRun>,
    paths: FxHashSet<NodePath>,
}

impl ImportGraphState {
    /// `false` if `path` equals an earlier path as a [`Path`] but not as a key, so one file would
    /// be two graph nodes, or if a labeled record was relinked. Either way, stop labeling. Labels
    /// of finished groups stay valid: they cannot reach modules discovered later.
    fn register_path(&mut self, path: &Arc<OsStr>) -> bool {
        self.run.valid.load(Ordering::Acquire) && self.paths.insert(NodePath(Arc::clone(path)))
    }
}

pub struct Runtime {
    cwd: Box<Path>,
    pub(super) linter: Linter,
    resolver: Option<Resolver>,
    track_dynamic_imports: bool,

    /// Pool of allocators for parsing and linting.
    allocator_pool: AllocatorPool,

    /// Separate pool of fixed-size allocators for copying AST before JS transfer.
    /// Only created when using the copy-to-fixed-allocator approach
    /// (both import plugin and JS plugins enabled).
    #[cfg(all(target_pointer_width = "64", target_endian = "little"))]
    js_allocator_pool: Option<AllocatorPool>,

    /// The module graph keyed by module paths. It is looked up when populating `loaded_modules`.
    /// The values are module records of sections (check the docs of `ProcessedModule.section_module_records`)
    /// Its entries are kept across groups because modules discovered in former groups could be referenced by modules in latter groups.
    ///
    /// `ModuleRecord` is a cyclic data structure.
    /// To make sure all `ModuleRecord` gets dropped after `Runtime` is dropped,
    /// `modules_by_path` must own `ModuleRecord` with `Arc`, all other references must use `Weak<ModuleRecord>`.
    modules_by_path: ModulesByPath,
    /// Collected disable directives from linted files
    pub(super) directives_store: DirectivesStore,
}

/// Resolved module requests of each section of a module.
type ModuleResolvedRequests = SmallVec<[Vec<ResolvedModuleRequest>; 1]>;

/// Groups of modules in `Runtime::resolve_modules`.
///
/// Groups that depend on each other's unfinished modules are merged. Merged groups are tracked like a
/// union-find: a group that was merged into another group points to it with `merged_into`.
#[derive(Default)]
struct ModuleGroups<'alloc_pool> {
    groups: Vec<ModuleGroup<'alloc_pool>>,
}

#[derive(Default)]
struct ModuleGroup<'alloc_pool> {
    /// The group this group was merged into.
    merged_into: Option<usize>,
    /// Whether all modules in this group are processed and its modules to be linted are dispatched.
    finished: bool,
    /// How many modules are queued but not processed in this group.
    pending_module_count: usize,
    /// How many modules from `sorted_paths` started this group.
    entry_count: usize,
    /// Modules that belong to `self.paths` in this group.
    /// They are passed to `on_module_to_lint` when the group finishes.
    modules_to_lint: Vec<ModuleToLint<'alloc_pool>>,
    /// Resolved module requests from modules in this group.
    /// This is used to populate `loaded_modules` when the group finishes.
    module_paths_and_resolved_requests: Vec<(Arc<OsStr>, ModuleResolvedRequests)>,
}

impl<'alloc_pool> ModuleGroups<'alloc_pool> {
    /// Id of the group that `push` adds next.
    fn next_id(&self) -> usize {
        self.groups.len()
    }

    /// Add a group started by `entry_count` modules from `sorted_paths`.
    fn push(&mut self, entry_count: usize) {
        self.groups.push(ModuleGroup {
            pending_module_count: entry_count,
            entry_count,
            ..ModuleGroup::default()
        });
    }

    /// Find the group that the group `id` was merged into.
    fn find(&mut self, id: usize) -> usize {
        let root = self.root(id);
        // Path compression
        let mut id = id;
        while let Some(parent) = self.groups[id].merged_into {
            self.groups[id].merged_into = Some(root);
            id = parent;
        }
        root
    }

    /// Like `find`, but without path compression, so it only needs `&self`.
    fn root(&self, mut id: usize) -> usize {
        while let Some(parent) = self.groups[id].merged_into {
            id = parent;
        }
        id
    }

    fn get_mut(&mut self, id: usize) -> &mut ModuleGroup<'alloc_pool> {
        &mut self.groups[id]
    }

    /// Merge two unfinished groups, which must be results of `find`. Returns the id of the merged group.
    fn merge(&mut self, a: usize, b: usize) -> usize {
        // Keep the group with more modules, so fewer modules are moved.
        let (into, from) = if self.groups[a].module_paths_and_resolved_requests.len()
            >= self.groups[b].module_paths_and_resolved_requests.len()
        {
            (a, b)
        } else {
            (b, a)
        };
        let from_group = take(&mut self.groups[from]);
        self.groups[from].merged_into = Some(into);
        let into_group = &mut self.groups[into];
        into_group.pending_module_count += from_group.pending_module_count;
        into_group.entry_count += from_group.entry_count;
        into_group.modules_to_lint.extend(from_group.modules_to_lint);
        into_group
            .module_paths_and_resolved_requests
            .extend(from_group.module_paths_and_resolved_requests);
        into
    }

    /// Merge `group_id` with `dep_group_id` when that dependency sits in a different unfinished group.
    ///
    /// Both ids must already be results of `find`. A finished group already has its modules in the
    /// graph, so it is left alone.
    fn merge_if_unfinished(&mut self, group_id: usize, dep_group_id: usize) -> usize {
        if dep_group_id != group_id && !self.groups[dep_group_id].finished {
            self.merge(group_id, dep_group_id)
        } else {
            group_id
        }
    }

    /// Every direct dependency of a group that is about to finish is either in this group or in a
    /// group that has already finished. The `unwrap` when linking `loaded_modules` only catches a
    /// dependency that was never processed at all.
    #[cfg(debug_assertions)]
    fn debug_assert_finished_group_deps(
        &self,
        group_id: usize,
        encountered_paths: &FxHashMap<Arc<OsStr>, usize>,
    ) {
        let group = &self.groups[group_id];
        for (_, sections) in &group.module_paths_and_resolved_requests {
            for request in sections.iter().flatten() {
                let dep_path = &request.resolved_requested_path;
                let dep_group = self.root(encountered_paths[dep_path]);
                debug_assert!(
                    dep_group == group_id || self.groups[dep_group].finished,
                    "group {group_id} finished while {} is in unfinished group {dep_group}",
                    dep_path.display()
                );
            }
        }
    }

    /// Every group that was not merged into another one has finished. `entries_in_flight == 0` is
    /// supposed to mean exactly that. If a counting bug clears the counter early, debug builds
    /// panic here instead of returning a partial graph. The other failure — the counter never
    /// reaching 0 — blocks forever on `recv`.
    #[cfg(debug_assertions)]
    fn debug_assert_roots_finished(&self) {
        for (id, group) in self.groups.iter().enumerate() {
            debug_assert!(
                group.merged_into.is_some() || group.finished,
                "group {id} is still unfinished at the end of the graph walk"
            );
        }
    }
}

/// Writes `loaded_modules` for the records of a finished group.
///
/// With `import_graph`, it also labels every file of the group with its strongly connected
/// component in the import graph, from the edges seen while linking. A finished group never
/// imports a later one, so its SCCs are complete, and imports into earlier groups cannot lead back.
fn link_group(
    modules_by_path: &ModulesByPath,
    requests_by_path: Vec<(Arc<OsStr>, ModuleResolvedRequests)>,
    import_graph: Option<&ImportGraphState>,
) {
    let modules = modules_by_path.pin();
    // Borrow the graph's keys, so request specifiers can still move into `loaded_modules`.
    let mut nodes: Vec<_> = requests_by_path
        .into_iter()
        .map(|(path, sections)| {
            let (path, records) = modules.get_key_value(&path).unwrap();
            (path, records, sections)
        })
        .collect();
    let import_graph = import_graph.filter(|state| state.run.valid.load(Ordering::Acquire));
    let mut edges = import_graph.map(|_| vec![Vec::new(); nodes.len()]);
    let indices: FxHashMap<&OsStr, usize> = if edges.is_some() {
        nodes.iter().enumerate().map(|(index, (path, _, _))| ((*path).as_ref(), index)).collect()
    } else {
        FxHashMap::default()
    };

    for (index, (_, records, sections)) in nodes.iter_mut().enumerate() {
        assert_eq!(
            records.len(),
            sections.len(),
            "This is an internal logic error. Please file an issue at https://github.com/oxc-project/oxc/issues",
        );
        for (record, requests) in records.iter().zip(take(sections)) {
            let mut loaded_modules = record.write_loaded_modules();
            for request in requests {
                // TODO: revise how to store multiple sections in loaded_modules
                let Some(target) = modules.get(&request.resolved_requested_path).unwrap().last()
                else {
                    continue;
                };
                if let Some(edges) = &mut edges
                    && let Some(&dependency) = indices.get(request.resolved_requested_path.as_ref())
                {
                    edges[index].push(dependency);
                }
                loaded_modules.insert(request.specifier, Arc::downgrade(target));
            }
        }
    }

    let (Some(import_graph), Some(edges)) = (import_graph, edges) else {
        return;
    };
    let components = cyclic_components(&edges);
    let group = Arc::new(ImportGraphGroup { run: Arc::clone(&import_graph.run), components });
    for (index, (_, records, _)) in nodes.into_iter().enumerate() {
        for record in records {
            record.set_import_graph_component(Arc::clone(&group), index);
        }
    }
}

/// Output of `Runtime::process_path`
struct ModuleProcessOutput<'alloc_pool> {
    /// All paths in `Runtime` are stored as `OsStr`, because `OsStr` hash is faster
    /// than `Path` - go checkout their source code.
    path: Arc<OsStr>,
    processed_module: ProcessedModule<'alloc_pool>,
}

/// A module processed from a path
#[derive(Default)]
struct ProcessedModule<'alloc_pool> {
    /// Module records of source sections, or diagnostics if parsing failed on that section.
    ///
    /// Modules with special extensions such as .vue could contain multiple source sections (see `PartialLoader`).
    /// Plain ts/js modules have one section. Using `SmallVec` to avoid allocations for plain modules.
    section_module_records: SmallVec<[Result<ResolvedModuleRecord, Vec<OxcDiagnostic>>; 1]>,

    /// Source code and semantic of the module.
    ///
    /// This value is required for linter to run on the module.  There are two cases where `content` is `None`:
    /// - Import plugin is enabled and the module is a dependency, which is processed only to construct the module graph, not for linting.
    /// - Couldn't get the source text of the module to lint, e.g. the file doesn't exist or the source isn't valid utf-8.
    ///
    /// Note that `content` is `Some` even if parsing is unsuccessful as long as the source to lint is valid utf-8.
    /// It is designed this way to cover the case where some but not all the sections fail to parse.
    content: Option<ModuleContent<'alloc_pool>>,
}

struct ResolvedModuleRequest {
    specifier: CompactStr,
    resolved_requested_path: Arc<OsStr>,
}

/// ModuleRecord with all specifiers in import statements resolved to real paths.
struct ResolvedModuleRecord {
    module_record: Arc<ModuleRecord>,
    resolved_module_requests: Vec<ResolvedModuleRequest>,
}

self_cell! {
    struct ModuleContent<'alloc_pool> {
        owner: AllocatorGuard<'alloc_pool>,
        #[not_covariant]
        dependent: ModuleContentDependent,
    }
}
struct ModuleContentDependent<'a> {
    source_text: &'a str,
    section_contents: SectionContents<'a>,
}

// SAFETY: `dependent` borrows from `owner` (the `Allocator`). They're safe to send together.
//
// One case doesn't fit that "sent together" picture: `ReplaceWith`'s panic path (in `oxc_allocator`)
// writes a dummy backed by its own dedicated, global `'static` allocator, which does not travel with
// this bundle. Sending is still sound, because each such dummy allocator is exclusively owned -
// reachable only through the single value that holds it, and mutated only via `&mut` to that value -
// so no two threads can touch one. The invariant this really rests on is single-ownership of each
// referenced allocator, not co-location.
unsafe impl Send for ModuleContent<'_> {}

/// source text and semantic for each source section. They are in the same order as `ProcessedModule.section_module_records`
type SectionContents<'a> = SmallVec<[SectionContent<'a>; 1]>;
struct SectionContent<'a> {
    source: JavaScriptSource,
    /// None if section parsing failed. The corresponding item with the same index in
    /// `ProcessedModule.section_module_records` would be `Err(Vec<OxcDiagnostic>)`.
    semantic: Option<Semantic<'a>>,
    /// Parser tokens for the section.
    /// Empty if section parsing failed, or if token collection was not requested (no JS plugins).
    parser_tokens: ArenaBox<'a, [Token]>,
}

/// A module with its source text and semantic, ready to be linted.
///
/// A `ModuleWithContent` is generated for each path in `runtime.paths`. It's basically the same
/// as [`ProcessedModule`], except `content` is non-Option.
struct ModuleToLint<'alloc_pool> {
    path: Arc<OsStr>,
    section_module_records: SmallVec<[Result<Arc<ModuleRecord>, Vec<OxcDiagnostic>>; 1]>,
    content: ModuleContent<'alloc_pool>,
}
impl<'alloc_pool> ModuleToLint<'alloc_pool> {
    fn from_processed_module(
        path: Arc<OsStr>,
        processed_module: ProcessedModule<'alloc_pool>,
    ) -> Option<Self> {
        processed_module.content.map(|content| Self {
            path,
            section_module_records: processed_module
                .section_module_records
                .into_iter()
                .map(|record_result| record_result.map(|ok| ok.module_record))
                .collect(),
            content,
        })
    }
}

/// A simple trait for the `Runtime` to load and save file from a filesystem
/// The `Runtime` uses OsFileSystem as a default
/// The Tester and `oxc_language_server` would like to provide the content from memory
pub trait RuntimeFileSystem {
    /// Read the file at `path` into `allocator`, as a [`Source`] with the given [`SourceType`].
    ///
    /// The file's contents do not need to be valid UTF-8 at this stage.
    ///
    /// # Errors
    /// Returns [`std::io::Error`] if the file cannot be read.
    fn read_source<'a>(
        &self,
        path: &Path,
        source_type: SourceType,
        allocator: &'a Allocator,
    ) -> Result<Source<'a>, std::io::Error>;

    /// write a file to the file system
    ///
    /// # Errors
    /// When the program does not have write permission for the file system
    fn write_file(&self, path: &Path, content: &str) -> Result<(), std::io::Error>;
}

pub struct OsFileSystem;

impl RuntimeFileSystem for OsFileSystem {
    /// Read the file at `path` from disk into `allocator`, as a [`Source`].
    fn read_source<'a>(
        &self,
        path: &Path,
        source_type: SourceType,
        allocator: &'a Allocator,
    ) -> Result<Source<'a>, std::io::Error> {
        Source::read_from_file_with_source_type(path, source_type, allocator)
    }

    fn write_file(&self, path: &Path, content: &str) -> Result<(), std::io::Error> {
        fs::write(path, content)
    }
}

impl Runtime {
    pub(super) fn new(linter: Linter, options: LintServiceOptions) -> Self {
        // If global thread pool wasn't already initialized, do it now.
        // This "locks" config for the thread pool, which ensures `rayon::current_num_threads()`
        // cannot change from now on.
        //
        // Initializing the thread pool without specifying `num_threads` produces a threadpool size
        // based on `std::thread::available_parallelism`. However, Rayon's docs state that:
        // > In the future, the default behavior may change to dynamically add or remove threads as needed.
        // https://docs.rs/rayon/1.11.0/rayon/struct.ThreadPoolBuilder.html#method.num_threads
        //
        // However, I (@overlookmotel) assume that would be considered a breaking change,
        // so we don't have to worry about it until Rayon v2.
        // When Rayon v2 is released and we upgrade to it, we'll need to revisit this and make sure
        // we still guarantee that thread count is locked.
        //
        // If thread pool was already initialized, this won't do anything.
        // `build_global` will return `Err` in that case, but we can ignore it.
        // That just means the config (and so number of threads) is already locked.
        // https://docs.rs/rayon/1.11.0/rayon/struct.ThreadPoolBuilder.html#method.build_global
        let _ = rayon::ThreadPoolBuilder::new().build_global();

        let thread_count = rayon::current_num_threads();

        // Create allocator pools.
        //
        // * If both JS plugins and import plugin enabled, use copy-to-fixed-allocator approach.
        //   This approach is to use standard allocators for parsing/linting (lower memory usage),
        //   and copy ASTs to a fixed-size allocator only when passing to JS plugins.
        //
        // * If JS plugins, but no import plugin, use fixed-size allocators for everything.
        //   Without import plugin, there's no danger of memory exhaustion, as no more than <thread count>
        //   ASTs are live at any given time.
        //
        // * If no JS plugins, use standard allocators for parsing/linting.
        #[cfg(all(target_pointer_width = "64", target_endian = "little"))]
        let (allocator_pool, js_allocator_pool) = if linter.has_external_linter() {
            if options.cross_module {
                (
                    AllocatorPool::new(thread_count),
                    Some(AllocatorPool::new_fixed_size(thread_count)),
                )
            } else {
                (AllocatorPool::new_fixed_size(thread_count), None)
            }
        } else {
            (AllocatorPool::new(thread_count), None)
        };

        #[cfg(not(all(target_pointer_width = "64", target_endian = "little")))]
        let allocator_pool = AllocatorPool::new(thread_count);

        let resolver = options.cross_module.then(|| Self::get_resolver(options.tsconfig));
        let track_dynamic_imports = resolver.is_some() && linter.may_enable_import_no_cycle();

        Self {
            allocator_pool,
            #[cfg(all(target_pointer_width = "64", target_endian = "little"))]
            js_allocator_pool,
            cwd: options.cwd,
            linter,
            resolver,
            track_dynamic_imports,
            modules_by_path: papaya::HashMap::builder()
                .hasher(BuildHasherDefault::default())
                .resize_mode(papaya::ResizeMode::Blocking)
                .build(),
            directives_store: DirectivesStore::new(),
        }
    }

    /// Get [`AllocatorPool`] for copying ASTs to fixed-size allocators, if one is required.
    fn js_allocator_pool(&self) -> Option<&AllocatorPool> {
        #[cfg(all(target_pointer_width = "64", target_endian = "little"))]
        let pool = self.js_allocator_pool.as_ref();

        #[cfg(not(all(target_pointer_width = "64", target_endian = "little")))]
        let pool = None;

        pool
    }

    fn get_resolver(tsconfig_path: Option<PathBuf>) -> Resolver {
        use oxc_resolver::{
            ResolveOptions, TsconfigDiscovery, TsconfigOptions, TsconfigReferences,
        };
        let tsconfig = match tsconfig_path {
            Some(path) if path.is_file() => Some(TsconfigDiscovery::Manual(TsconfigOptions {
                config_file: path,
                references: TsconfigReferences::Auto,
            })),
            Some(_) => None, // Path provided but file doesn't exist
            None => Some(TsconfigDiscovery::Auto),
        };
        let extension_alias = tsconfig.as_ref().map_or_else(Vec::new, |_| {
            vec![
                (".js".into(), vec![".js".into(), ".ts".into()]),
                (".mjs".into(), vec![".mjs".into(), ".mts".into()]),
                (".cjs".into(), vec![".cjs".into(), ".cts".into()]),
            ]
        });
        Resolver::new(ResolveOptions {
            extensions: VALID_EXTENSIONS.iter().map(|ext| format!(".{ext}")).collect(),
            main_fields: vec!["module".into(), "main".into()],
            condition_names: vec!["module".into(), "import".into()],
            extension_alias,
            tsconfig,
            ..ResolveOptions::default()
        })
    }

    /// Read the file at `path` into `allocator`.
    ///
    /// Returns `None` if the file's extension is not supported.
    /// Returns `Some(Err(..))` if the file cannot be read, or is 4 GiB or larger.
    ///
    /// The file is not checked to be valid UTF-8. `process_source` does that.
    fn get_source<'a>(
        file_system: &(dyn RuntimeFileSystem + Sync + Send),
        path: &Path,
        ext: &str,
        allocator: &'a Allocator,
    ) -> Option<Result<Source<'a>, Error>> {
        let source_type = SourceType::from_path(path);
        let not_supported_yet =
            source_type.as_ref().is_err_and(|_| !LINT_PARTIAL_LOADER_EXTENSIONS.contains(&ext));
        if not_supported_yet {
            return None;
        }

        let mut source_type = source_type.unwrap_or_default();
        // Treat JS and JSX files to maximize chance of parsing files.
        if source_type.is_javascript() {
            source_type = source_type.with_jsx(true);
        }

        let source = match file_system.read_source(path, source_type, allocator) {
            Ok(source) => source,
            Err(e) => return Some(Err(Self::open_file_error(path, e))),
        };

        // Offsets of sections and of diagnostics within a file are `u32`s,
        // so the file must be no longer than `u32::MAX` bytes
        if u32::try_from(source.len()).is_err() {
            return Some(Err(Self::open_file_error(path, "File is 4 GiB or larger")));
        }

        Some(Ok(source))
    }

    /// Create the diagnostic for a file which cannot be opened, with `reason` for the failure.
    fn open_file_error(path: &Path, reason: impl Display) -> Error {
        OxcDiagnostic::error(format!(
            "Failed to open file {} with error \"{reason}\"",
            path.display()
        ))
        .into()
    }

    /// Prepare entry modules for linting.
    ///
    /// `on_module_to_lint` is called for each entry modules in `paths` when it's ready for linting,
    /// which means all its dependencies are resolved if import plugin is enabled.
    fn resolve_modules<'a>(
        &'a self,
        file_system: &'a (dyn RuntimeFileSystem + Sync + Send),
        paths: &'a IndexSet<Arc<OsStr>, FxBuildHasher>,
        scope: &Scope<'a>,
        check_syntax_errors: bool,
        tx_error: Option<&'a DiagnosticSender>,
        on_module_to_lint: impl Fn(&'a Self, ModuleToLint) + Send + Sync + Clone + 'a,
    ) {
        if !self.is_cross_module() {
            paths.par_iter().for_each(|path| {
                let output =
                    self.process_path(file_system, paths, path, check_syntax_errors, tx_error);
                let Some(entry) =
                    ModuleToLint::from_processed_module(output.path, output.processed_module)
                else {
                    return;
                };
                on_module_to_lint(self, entry);
            });
            return;
        }
        // The goal of code below is to construct the module graph bootstrapped by the entry modules (`paths`),
        // and call `on_entry` when all dependencies of that entry is resolved. We want to call `on_entry` for each
        // entry as soon as possible, so that the memory for source texts and semantics can be released early.

        // Sorting paths to make deeper paths appear first.
        // Consider a typical scenario:
        //
        // - src/index.js
        // - src/a/foo.js
        // - src/b/bar.js
        // ..... (thousands of sources)
        // - src/very/deep/path/baz.js
        //
        // All paths above are in `paths`. `src/index.js`, the entrypoint of the application, references
        // almost all the other paths as its direct or indirect dependencies.
        //
        // If we construct the module graph starting from `src/index.js`, contents (sources and semantics) of
        // all these paths must stay in memory (because they are both entries and part of `src/index.js` dependencies)
        // until the last dependency is processed.
        // The more efficient way is to start from "leaf" modules: their dependencies are ready earlier, thus we
        // can run lint on them and then released their content earlier.
        //
        // But it's impossible to know which ones are "leaf" modules before parsing even starts. Here we assume
        // deeper paths are more likely to be leaf modules  (src/very/deep/path/baz.js is likely to have
        // fewer dependencies than src/index.js).
        // This heuristic is not always true, but it works well enough for real world codebases.

        // Create a sorted copy of paths for processing
        let mut sorted_paths: Vec<_> = paths.iter().cloned().collect();
        // Longer paths first: they tend to be deeper in the directory tree, which is the
        // "deeper paths first" heuristic described above. Length differs on the common path,
        // so that comparison stays O(1). Equal lengths tie-break on path bytes. Without that,
        // `par_sort_unstable_by` may order equal-length paths differently each run and the
        // groups change with it.
        sorted_paths.par_sort_unstable_by(|a, b| b.len().cmp(&a.len()).then_with(|| a.cmp(b)));

        // The general idea is processing `sorted_paths` and their dependencies in groups. A group starts from modules
        // in `sorted_paths` and grows with their dependencies. When all modules in a group are processed, we run lint
        // on the group's modules to be linted and drop their sources and semantics, but keep the module graph.
        //
        // `threads * 4` was measured on AFFiNE@97cc814a when the next group waited for the previous one to finish.
        // Groups overlap now, so this is the size of one batch, not the number of files resident at once.
        let group_size = rayon::current_num_threads() * 4;

        // New batches start while earlier ones are still open, so the pool does not go idle at the end of a batch.
        // The loop condition is `entries_in_flight < 2 * group_size`, and the batch just started can hold another
        // `group_size` entries, so unfinished batches can contain `3 * group_size - 1` entry files. Dependencies
        // pulled in by those entries (including lint targets discovered as dependencies, and groups merged into
        // one component) are not counted by `entries_in_flight`.
        let max_entries_in_flight = group_size * 2;

        // Set self to immutable reference so it can be shared among spawned tasks.
        let me: &Self = self;

        // `encountered_paths` maps paths that are queued to process to the id of the group they were queued in.
        // It prevents duplicated processing. Its keys are a superset of keys of `modules_by_path`.
        let mut encountered_paths = FxHashMap::<Arc<OsStr>, usize>::with_capacity_and_hasher(
            sorted_paths.len(),
            FxBuildHasher,
        );

        let mut groups = ModuleGroups::default();

        // How many modules from `sorted_paths` started unfinished groups.
        // A group finishes only after every module queued into it has been processed. The loop starts any
        // further groups before testing this, so zero means every file has been processed.
        let mut entries_in_flight = 0usize;

        // There are two sets of threads: threads for the graph and threads for the modules.
        // - The graph thread is the one thread that calls `resolve_modules`. It's the only thread that updates the module graph, so no need for locks.
        // - Module threads accept paths and produces `ModuleProcessOutput` (the logic is in `self.process_path`). They are isolated to each
        //   other and paralleled in the rayon thread pool.

        // This channel is for posting `ModuleProcessOutput` from module threads to the graph thread.
        let (tx_process_output, rx_process_output) = mpsc::channel::<ModuleProcessOutput>();

        // Labels files with their import-graph SCCs while linking; see `link_group`.
        let mut import_graph = Some(ImportGraphState::default());

        // Whether the graph thread is one of rayon's worker threads. It's not when `scope` was created by
        // `rayon::in_place_scope` outside of the thread pool.
        let is_worker_thread = rayon::current_thread_index().is_some();

        let spawn_process_path = |path: Arc<OsStr>| {
            let tx_process_output = tx_process_output.clone();
            scope.spawn(move |_| {
                tx_process_output
                    .send(me.process_path(file_system, paths, &path, check_syntax_errors, tx_error))
                    .unwrap();
            });
        };

        // The cursor of `sorted_paths` that points to the start path of the next group.
        let mut group_start = 0usize;

        // Each iteration of this loop adds one module to the module graph.
        loop {
            // Start new groups by processing modules to be linted.
            while entries_in_flight < max_entries_in_flight && group_start < sorted_paths.len() {
                // Paths already queued as dependencies of an earlier group are skipped. The group is
                // created only after the batch is known, so its id is the index `push` assigns.
                let mut batch = Vec::new();
                while batch.len() < group_size && group_start < sorted_paths.len() {
                    let path = Arc::clone(&sorted_paths[group_start]);
                    group_start += 1;
                    if !encountered_paths.contains_key(&path) {
                        batch.push(path);
                    }
                }
                if batch.is_empty() {
                    break;
                }
                let group_id = groups.next_id();
                let entry_count = batch.len();
                groups.push(entry_count);
                entries_in_flight += entry_count;
                for path in batch {
                    encountered_paths.insert(Arc::clone(&path), group_id);
                    spawn_process_path(path);
                }
            }

            if entries_in_flight == 0 {
                #[cfg(debug_assertions)]
                groups.debug_assert_roots_finished();
                break;
            }

            let ModuleProcessOutput { path, mut processed_module } = if is_worker_thread {
                // Most heavy-lifting is done in the module threads. The graph thread would be mostly idle if it
                // only updates the graph and blocks on awaiting `rx_process_output`.
                // To avoid this waste, the graph module peeks the `rx_process_output` without blocking, and ...
                let Ok(output) = rx_process_output.try_recv() else {
                    // yield if `rx_process_output` is empty, giving rayon chances to dispatch module processing or linting to this thread.
                    rayon::yield_now();
                    continue;
                };
                output
            } else {
                // The graph thread is not one of rayon's worker threads, so blocking it doesn't take a thread
                // away from module processing or linting. Blocking also means that the graph thread picks up
                // each output as soon as it arrives, rather than after finishing whatever job it yielded to.
                //
                // A module job that panics never sends, so this `recv` does not return and rayon's scope never
                // reaches panic propagation. Release builds set `panic = "abort"`. The previous `try_recv` loop
                // hung in that situation as well (spinning), so blocking here is not a new failure mode.
                rx_process_output.recv().unwrap()
            };

            if import_graph.as_mut().is_some_and(|state| !state.register_path(&path)) {
                import_graph = None;
            }

            let mut group_id = groups.find(encountered_paths[&path]);
            groups.get_mut(group_id).pending_module_count -= 1;

            // Spawns tasks for processing dependencies to module threads
            for record_result in &processed_module.section_module_records {
                let Ok(record) = record_result.as_ref() else {
                    continue;
                };
                for request in &record.resolved_module_requests {
                    let dep_path = &request.resolved_requested_path;
                    // Most dependencies are already queued, so look up before cloning the `Arc` for the key.
                    if let Some(&queued_in) = encountered_paths.get(dep_path) {
                        // If the dependency is in another unfinished group, it or its dependencies may not be
                        // processed yet, so neither group can finish before the other. Merge them into one group.
                        let dep_group_id = groups.find(queued_in);
                        group_id = groups.merge_if_unfinished(group_id, dep_group_id);
                    } else {
                        encountered_paths.insert(Arc::clone(dep_path), group_id);
                        spawn_process_path(Arc::clone(dep_path));
                        groups.get_mut(group_id).pending_module_count += 1;
                    }
                }
            }

            // Populate this module to `modules_by_path`
            self.modules_by_path.pin().insert(
                Arc::clone(&path),
                processed_module
                    .section_module_records
                    .iter()
                    .filter_map(|resolved_module_record| {
                        Some(Arc::clone(&resolved_module_record.as_ref().ok()?.module_record))
                    })
                    .collect(),
            );

            // We want to write to `loaded_modules` when the dependencies of this module are processed, but it's hard
            // to track when that happens, so here we store dependency relationships in `module_paths_and_resolved_requests`,
            // and use it to populate `loaded_modules` after the group's `pending_module_count` reaches 0. That's when all
            // dependencies in this group are processed.
            {
                let group = groups.get_mut(group_id);
                group.module_paths_and_resolved_requests.push((
                    Arc::clone(&path),
                    processed_module
                        .section_module_records
                        .iter_mut()
                        .filter_map(|record_result| {
                            Some(take(&mut record_result.as_mut().ok()?.resolved_module_requests))
                        })
                        .collect(),
                ));

                // This module has `content` which means it's one of `self.paths`.
                // Store it to `modules_to_lint`
                if let Some(entry_module) =
                    ModuleToLint::from_processed_module(path, processed_module)
                {
                    group.modules_to_lint.push(entry_module);
                }

                if group.pending_module_count > 0 {
                    continue;
                }
            }

            #[cfg(debug_assertions)]
            groups.debug_assert_finished_group_deps(group_id, &encountered_paths);

            // Now all dependencies in this group are processed.
            let group = groups.get_mut(group_id);
            group.finished = true;
            entries_in_flight -= group.entry_count;

            // Writing to `loaded_modules` based on `module_paths_and_resolved_requests`.
            // `take` drops the vec's capacity; `drain` would keep it for the rest of the run.
            // This stays serial: from a non-worker graph thread, a parallel iterator is injected behind the parses
            // already queued, and the graph thread would block until they all ran. It must also finish before the
            // lint jobs below are spawned, because they read `loaded_modules` of this group and finished groups.
            link_group(
                &self.modules_by_path,
                take(&mut group.module_paths_and_resolved_requests),
                import_graph.as_ref(),
            );

            // From a non-worker these land on rayon's FIFO injector, behind parses already queued.
            // Running them first was measured on VS Code and AFFiNE (4 cores) and did not lower peak RSS.
            for entry in take(&mut group.modules_to_lint) {
                let on_entry = on_module_to_lint.clone();
                scope.spawn(move |_| {
                    on_entry(me, entry);
                });
            }
        }
    }

    pub(super) fn run<const TIMINGS: bool>(
        &self,
        file_system: &(dyn RuntimeFileSystem + Sync + Send),
        paths: Vec<Arc<OsStr>>,
        tx_error: &DiagnosticSender,
        diff_manager: &Arc<DiffManager>,
        rule_timing_store: Option<&RuleTimingStore>,
    ) {
        self.run_impl::<TIMINGS>(file_system, paths, tx_error, diff_manager, rule_timing_store);
    }

    fn is_cross_module(&self) -> bool {
        self.resolver.is_some()
    }

    fn with_module_scope<'scope>(&self, op: impl FnOnce(&Scope<'scope>) + Send) {
        // With imports, keep the graph loop on the caller so waiting for parses leaves all workers
        // available. Without imports, `scope` runs the parallel parse/lint loop on a pool worker.
        if self.is_cross_module() {
            rayon::in_place_scope(op);
        } else {
            rayon::scope(op);
        }
    }

    fn run_impl<const TIMINGS: bool>(
        &self,
        file_system: &(dyn RuntimeFileSystem + Sync + Send),
        paths: Vec<Arc<OsStr>>,
        tx_error: &DiagnosticSender,
        diff_manager: &Arc<DiffManager>,
        rule_timing_store: Option<&RuleTimingStore>,
    ) {
        self.modules_by_path.pin().reserve(paths.len());
        let paths_set: IndexSet<Arc<OsStr>, FxBuildHasher> = paths.into_iter().collect();

        self.with_module_scope(|scope| {
            self.resolve_modules(
                file_system,
                &paths_set,
                scope,
                true,
                Some(tx_error),
                move |me, mut module_to_lint| {
                    module_to_lint.content.with_dependent_mut(|allocator_guard, dep| {
                        // If there are fixes, we will accumulate all of them and write to the file at the end.
                        // This means we do not write multiple times to the same file if there are multiple sources
                        // in the same file (for example, multiple scripts in an `.astro` file).
                        let mut new_source_text = Cow::from(dep.source_text);

                        let path = Path::new(&module_to_lint.path);

                        assert_eq!(
                            module_to_lint.section_module_records.len(),
                            dep.section_contents.len()
                        );

                        let respect_eslint_disable_directives =
                            me.linter.respect_eslint_disable_directives();
                        let context_sub_hosts: Vec<ContextSubHost<'_>> = module_to_lint
                            .section_module_records
                            .into_iter()
                            .zip(dep.section_contents.drain(..))
                            .filter_map(|(record_result, section)| match record_result {
                                Ok(module_record) => Some(ContextSubHost::new(
                                    section.semantic.unwrap(),
                                    Arc::clone(&module_record),
                                    section.source.start,
                                    ContextSubHostOptions {
                                        framework_options: section.source.framework_options,
                                        parser_tokens: section.parser_tokens,
                                        respect_eslint_disable_directives,
                                        ..Default::default()
                                    },
                                )),
                                Err(messages) => {
                                    if !messages.is_empty() {
                                        let diagnostics = DiagnosticService::wrap_diagnostics(
                                            &me.cwd,
                                            path,
                                            dep.source_text,
                                            messages,
                                        );
                                        tx_error.send(diagnostics).unwrap();
                                    }
                                    None
                                }
                            })
                            .collect();

                        if context_sub_hosts.is_empty() {
                            return;
                        }

                        let (mut messages, disable_directives) =
                            me.linter.run_with_disable_directives::<TIMINGS>(
                                path,
                                context_sub_hosts,
                                allocator_guard,
                                me.js_allocator_pool(),
                                rule_timing_store,
                            );

                        // Store the disable directives for this file
                        if let Some(mut disable_directives) = disable_directives {
                            if me.linter.options().fix.is_some() {
                                disable_directives.record_source(dep.source_text);
                            }
                            me.directives_store.insert(path.to_path_buf(), disable_directives);
                        }

                        if me.linter.options().fix.is_some() {
                            let fix_result = Fixer::new(
                                dep.source_text,
                                messages,
                                SourceType::from_path(path).ok().map(|st| {
                                    if st.is_javascript() { st.with_jsx(true) } else { st }
                                }),
                            )
                            .fix();
                            if fix_result.fixed {
                                // write to file, replacing only the changed part
                                let start = 0;
                                let end = start + dep.source_text.len();
                                new_source_text
                                    .to_mut()
                                    .replace_range(start..end, &fix_result.fixed_code);
                            }

                            messages = fix_result.messages;
                        }

                        if !diff_manager.skip() {
                            messages = diff_manager.collect_file(path, &self.cwd, messages);
                        }

                        if !messages.is_empty() {
                            let errors = messages.into_iter().map(Into::into).collect();
                            let diagnostics = DiagnosticService::wrap_diagnostics(
                                &me.cwd,
                                path,
                                dep.source_text,
                                errors,
                            );
                            tx_error.send(diagnostics).unwrap();
                        }

                        // If the new source text is owned, that means it was modified,
                        // so we write the new source text to the file.
                        if let Cow::Owned(new_source_text) = &new_source_text
                            && let Err(error) = file_system.write_file(path, new_source_text)
                        {
                            tx_error
                                .send(vec![
                                    OxcDiagnostic::error(format!(
                                        "Failed to write file {} with error \"{error}\"",
                                        path.display()
                                    ))
                                    .into(),
                                ])
                                .unwrap();
                        }
                    });
                },
            );
        });
    }

    // language_server: the language server needs line and character position
    // the struct not using `oxc_diagnostic::Error, because we are just collecting information
    // and returning it to the client to let him display it.
    pub(super) fn run_source(
        &self,
        file_system: &(dyn RuntimeFileSystem + Sync + Send),
        paths: Vec<Arc<OsStr>>,
    ) -> Vec<Message> {
        use std::sync::Mutex;

        self.modules_by_path.pin().reserve(paths.len());
        let paths_set: IndexSet<Arc<OsStr>, FxBuildHasher> = paths.into_iter().collect();

        let messages = Mutex::new(Vec::<Message>::new());
        self.with_module_scope(|scope| {
            self.resolve_modules(
                file_system,
                &paths_set,
                scope,
                true,
                None,
                |me, mut module_to_lint| {
                    module_to_lint.content.with_dependent_mut(
                        |allocator_guard,
                         ModuleContentDependent { source_text: _, section_contents }| {
                            assert_eq!(
                                module_to_lint.section_module_records.len(),
                                section_contents.len()
                            );

                            let respect_eslint_disable_directives =
                                me.linter.respect_eslint_disable_directives();
                            let context_sub_hosts: Vec<ContextSubHost<'_>> = module_to_lint
                                .section_module_records
                                .into_iter()
                                .zip(section_contents.drain(..))
                                .filter_map(|(record_result, section)| match record_result {
                                    Ok(module_record) => Some(ContextSubHost::new(
                                        section.semantic.unwrap(),
                                        Arc::clone(&module_record),
                                        section.source.start,
                                        ContextSubHostOptions {
                                            framework_options: section.source.framework_options,
                                            parser_tokens: section.parser_tokens,
                                            respect_eslint_disable_directives,
                                            ..Default::default()
                                        },
                                    )),
                                    Err(diagnostics) => {
                                        if !diagnostics.is_empty() {
                                            messages.lock().unwrap().extend(
                                                diagnostics.into_iter().map(|diagnostic| {
                                                    Message::new(diagnostic, PossibleFixes::None)
                                                }),
                                            );
                                        }
                                        None
                                    }
                                })
                                .collect();

                            if context_sub_hosts.is_empty() {
                                return;
                            }

                            let path = Path::new(&module_to_lint.path);

                            let (section_messages, disable_directives) =
                                me.linter.run_with_disable_directives::<false>(
                                    path,
                                    context_sub_hosts,
                                    allocator_guard,
                                    me.js_allocator_pool(),
                                    None,
                                );

                            if let Some(disable_directives) = disable_directives {
                                me.directives_store.insert(path.to_path_buf(), disable_directives);
                            }

                            messages.lock().unwrap().extend(section_messages);
                        },
                    );
                },
            );
        });

        messages.into_inner().unwrap()
    }

    pub(super) fn collect_parse_diagnostics(
        &self,
        file_system: &(dyn RuntimeFileSystem + Sync + Send),
        paths: Vec<Arc<OsStr>>,
        tx_error: &DiagnosticSender,
    ) {
        self.modules_by_path.pin().reserve(paths.len());
        let paths_set: IndexSet<Arc<OsStr>, FxBuildHasher> = paths.into_iter().collect();

        self.with_module_scope(|scope| {
            self.resolve_modules(
                file_system,
                &paths_set,
                scope,
                true,
                Some(tx_error),
                |me, mut module_to_lint| {
                    module_to_lint.content.with_dependent_mut(
                        |_allocator_guard,
                         ModuleContentDependent { source_text, section_contents }| {
                            assert_eq!(
                                module_to_lint.section_module_records.len(),
                                section_contents.len()
                            );

                            for (record_result, _section) in module_to_lint
                                .section_module_records
                                .into_iter()
                                .zip(section_contents.drain(..))
                            {
                                match record_result {
                                    Ok(_) => {}
                                    Err(diagnostics) => {
                                        if !diagnostics.is_empty() {
                                            let wrapped = DiagnosticService::wrap_diagnostics(
                                                &me.cwd,
                                                Path::new(&module_to_lint.path),
                                                source_text,
                                                diagnostics,
                                            );
                                            tx_error.send(wrapped).unwrap();
                                        }
                                    }
                                }
                            }
                        },
                    );
                },
            );
        });
    }

    #[cfg(test)]
    pub(super) fn run_test_source(
        &self,
        file_system: &(dyn RuntimeFileSystem + Sync + Send),
        paths: Vec<Arc<OsStr>>,
        check_syntax_errors: bool,
        tx_error: &DiagnosticSender,
    ) -> Vec<Message> {
        use std::sync::Mutex;

        self.modules_by_path.pin().reserve(paths.len());
        let paths_set: IndexSet<Arc<OsStr>, FxBuildHasher> = paths.into_iter().collect();

        let messages = Mutex::new(Vec::<Message>::new());
        self.with_module_scope(|scope| {
            self.resolve_modules(
                file_system,
                &paths_set,
                scope,
                check_syntax_errors,
                Some(tx_error),
                |me, mut module| {
                    module.content.with_dependent_mut(|allocator_guard, ModuleContentDependent {
                        source_text: _,
                        section_contents,
                    }| {
                        assert_eq!(module.section_module_records.len(), section_contents.len());

                        let respect_eslint_disable_directives =
                            me.linter.respect_eslint_disable_directives();
                        let context_sub_hosts: Vec<ContextSubHost<'_>> = module
                            .section_module_records
                            .into_iter()
                            .zip(section_contents.drain(..))
                            .filter_map(|(record_result, section)| match record_result {
                                Ok(module_record) => Some(ContextSubHost::new(
                                    section.semantic.unwrap(),
                                    Arc::clone(&module_record),
                                    section.source.start,
                                    ContextSubHostOptions {
                                        framework_options: section.source.framework_options,
                                        parser_tokens: section.parser_tokens,
                                        respect_eslint_disable_directives,
                                        ..Default::default()
                                    },
                                )),
                                Err(errors) => {
                                    if !errors.is_empty() {
                                        messages.lock().unwrap().extend(
                                            errors.into_iter().map(|err| {
                                                Message::new(err, PossibleFixes::None)
                                            }),
                                        );
                                    }
                                    None
                                }
                            })
                            .collect();

                        if context_sub_hosts.is_empty() {
                            return;
                        }

                        messages.lock().unwrap().extend(
                            me.linter.run(Path::new(&module.path), context_sub_hosts, allocator_guard),
                        );
                    });
                },
            );
        });
        messages.into_inner().unwrap()
    }

    fn process_path<'a>(
        &'a self,
        file_system: &(dyn RuntimeFileSystem + Sync + Send),
        paths: &IndexSet<Arc<OsStr>, FxBuildHasher>,
        path: &Arc<OsStr>,
        check_syntax_errors: bool,
        tx_error: Option<&DiagnosticSender>,
    ) -> ModuleProcessOutput<'a> {
        let processed_module = self
            .process_path_to_module(file_system, paths, path, check_syntax_errors, tx_error)
            .unwrap_or_default();
        ModuleProcessOutput { path: Arc::clone(path), processed_module }
    }

    fn process_path_to_module<'a>(
        &'a self,
        file_system: &(dyn RuntimeFileSystem + Sync + Send),
        paths: &IndexSet<Arc<OsStr>, FxBuildHasher>,
        path: &Arc<OsStr>,
        check_syntax_errors: bool,
        tx_error: Option<&DiagnosticSender>,
    ) -> Option<ProcessedModule<'a>> {
        let ext = Path::new(path).extension().and_then(OsStr::to_str)?;

        if SourceType::from_path(Path::new(path))
            .as_ref()
            .is_err_and(|_| !LINT_PARTIAL_LOADER_EXTENSIONS.contains(&ext))
        {
            return None;
        }

        let allocator_guard = self.allocator_pool.get();

        if paths.contains(path) {
            let mut records =
                SmallVec::<[Result<ResolvedModuleRecord, Vec<OxcDiagnostic>>; 1]>::new();

            let module_content = ModuleContent::try_new(allocator_guard, |allocator_guard| {
                let allocator = &**allocator_guard;

                let Some(source) = Self::get_source(file_system, Path::new(path), ext, allocator)
                else {
                    return Err(());
                };

                let mut source = match source {
                    Ok(source) => source,
                    Err(e) => {
                        if let Some(tx_error) = tx_error {
                            tx_error.send(vec![e]).unwrap();
                        }
                        return Err(());
                    }
                };

                let mut section_contents = SmallVec::new();
                records = self.process_source(
                    Path::new(path),
                    ext,
                    check_syntax_errors,
                    &mut source,
                    Some(&mut section_contents),
                );

                // Get the text of the whole file.
                // `process_source` checked the file is valid UTF-8, and `source` has recorded
                // the result. So this only checks the file again if that check failed.
                let source_text = match source.into_str() {
                    Ok(source_text) => source_text,
                    Err(e) => {
                        if let Some(tx_error) = tx_error {
                            let error = Self::open_file_error(Path::new(path), e);
                            tx_error.send(vec![error]).unwrap();
                        }
                        return Err(());
                    }
                };

                Ok(ModuleContentDependent { source_text, section_contents })
            });
            let module_content = module_content.ok()?;

            Some(ProcessedModule { section_module_records: records, content: Some(module_content) })
        } else {
            let allocator = &*allocator_guard;

            let source = Self::get_source(file_system, Path::new(path), ext, allocator)?;

            let mut source = match source {
                Ok(source) => source,
                Err(e) => {
                    if let Some(tx_error) = tx_error {
                        tx_error.send(vec![e]).unwrap();
                    }
                    return None;
                }
            };

            let records =
                self.process_source(Path::new(path), ext, check_syntax_errors, &mut source, None);

            // Report the file if it's not valid UTF-8.
            // As above, this only checks the file again if `process_source`'s check failed.
            if let Err(e) = source.as_str() {
                if let Some(tx_error) = tx_error {
                    let error = Self::open_file_error(Path::new(path), e);
                    tx_error.send(vec![error]).unwrap();
                }
                return None;
            }

            Some(ProcessedModule { section_module_records: records, content: None })
        }
    }

    /// Find the sections of JS/TS code in `source`, parse them, and build a module record for each.
    ///
    /// If `out_sections` is `Some`, the sections' semantics and tokens are pushed to it.
    ///
    /// This checks that the file is valid UTF-8, and `source` records the result.
    /// If it's not valid, no section is parsed successfully. Caller must check the result,
    /// with [`Source::as_str`] or [`Source::into_str`], and report the file if it's not valid.
    fn process_source<'a>(
        &self,
        path: &Path,
        ext: &str,
        check_syntax_errors: bool,
        source: &mut Source<'a>,
        mut out_sections: Option<&mut SectionContents<'a>>,
    ) -> SmallVec<[Result<ResolvedModuleRecord, Vec<OxcDiagnostic>>; 1]> {
        let section_sources = if let Some(loader) = PartialLoader::from_ext(ext) {
            // Partial loaders search the text of the file, so it must be valid UTF-8.
            // `source` records that it is, so the parser does not check the sections again.
            let Ok(source_text) = source.as_str() else {
                // Callers produce an error for invalid UTF-8
                return SmallVec::new();
            };

            loader.parse(source_text)
        } else {
            // The whole file is 1 section. The parser checks that it's valid UTF-8.
            // `get_source` checked the file is shorter than 4 GiB.
            #[expect(clippy::cast_possible_truncation)]
            let len = source.len() as u32;
            vec![JavaScriptSource::new(source.source_type(), len)]
        };

        let mut section_module_records = SmallVec::<
            [Result<ResolvedModuleRecord, Vec<OxcDiagnostic>>; 1],
        >::with_capacity(section_sources.len());

        // Only linted files need their semantics.
        let is_linted = out_sections.is_some();

        // Sections must be parsed in the order they appear in the file, and must not overlap.
        // `Source::parse_section` panics otherwise. Partial loaders return them in that order.
        for section_source in section_sources {
            match self.process_source_section(
                path,
                source,
                section_source,
                check_syntax_errors,
                is_linted,
            ) {
                Ok((record, semantic, parser_tokens)) => {
                    section_module_records.push(Ok(record));
                    if let Some(sections) = &mut out_sections {
                        sections.push(SectionContent {
                            source: section_source,
                            semantic: Some(semantic),
                            parser_tokens,
                        });
                    }
                }
                Err(err) => {
                    let err: Vec<OxcDiagnostic> = err
                        .into_iter()
                        .map(|mut diagnostic| {
                            for label in &mut diagnostic.labels {
                                label.set_span_offset(label.offset() + section_source.start);
                            }
                            diagnostic
                        })
                        .collect();

                    section_module_records.push(Err(err));
                    if let Some(sections) = &mut out_sections {
                        sections.push(SectionContent {
                            source: section_source,
                            semantic: None,
                            parser_tokens: ArenaBox::new_empty_boxed_slice(),
                        });
                    }
                }
            }
        }
        section_module_records
    }

    /// Parse `section_source` (a section of `source`) in place, and build its semantic
    /// and module record.
    ///
    /// Returns diagnostics if parsing or semantic analysis fails.
    /// Their spans are relative to the start of the section.
    #[expect(clippy::type_complexity)]
    fn process_source_section<'a>(
        &self,
        path: &Path,
        source: &mut Source<'a>,
        section_source: JavaScriptSource,
        check_syntax_errors: bool,
        is_linted: bool,
    ) -> Result<(ResolvedModuleRecord, Semantic<'a>, ArenaBox<'a, [Token]>), Vec<OxcDiagnostic>>
    {
        let collect_tokens = self.linter.has_external_linter();
        let ret = source.parse_section_with_config(
            section_source.source_type,
            section_source.start as usize,
            section_source.end as usize,
            ParseOptions {
                parse_regular_expression: true,
                allow_return_outside_function: true,
                build_module_record: true,
                ..ParseOptions::default()
            },
            RuntimeParserConfig::new(collect_tokens),
        );

        if !ret.diagnostics.is_empty() {
            return Err(if ret.is_flow_language { vec![] } else { ret.diagnostics.into() });
        }

        // Collect literal `import()` requests from the parse AST before semantic analysis.
        let parser_module_record = ret.module_record.as_ref().unwrap();
        let dynamic_requested_modules = self.track_dynamic_imports.then(|| {
            ModuleRecord::collect_literal_dynamic_requests(&ret.program, parser_module_record)
        });

        // The semantic of a dependency which is not linted is only used to find out if it has errors,
        // so skip the AST nodes and control flow graph, which only rules read.
        let semantic_builder =
            if is_linted { SemanticBuilder::new_linter() } else { SemanticBuilder::new_compiler() };
        let semantic_ret = semantic_builder
            .with_check_syntax_error(check_syntax_errors)
            .build(source.allocator().alloc(ret.program));

        if !semantic_ret.diagnostics.is_empty() {
            return Err(semantic_ret.diagnostics.into());
        }

        let mut semantic = semantic_ret.semantic;
        semantic.set_irregular_whitespaces(ret.irregular_whitespaces);

        let mut module_record = ModuleRecord::new(path, parser_module_record, &semantic);
        if let Some(dynamic_requested_modules) = dynamic_requested_modules {
            module_record.dynamic_requested_modules = dynamic_requested_modules;
        }
        let module_record = Arc::new(module_record);

        let tokens = ret.tokens.into_boxed_slice();

        let mut resolved_module_requests: Vec<ResolvedModuleRequest> = vec![];

        // If import plugin is enabled.
        if let Some(resolver) = &self.resolver {
            // Retrieve all dependent modules from this module.
            resolved_module_requests = module_record
                .requested_modules
                .keys()
                .filter_map(|specifier| {
                    let resolution = resolver.resolve_file(path, specifier).ok()?;
                    Some(ResolvedModuleRequest {
                        specifier: specifier.clone(),
                        resolved_requested_path: Arc::<OsStr>::from(resolution.path().as_os_str()),
                    })
                })
                .collect();
            resolved_module_requests.extend(
                module_record.dynamic_requested_modules.keys().filter_map(|specifier| {
                    if module_record.requested_modules.contains_key(specifier.as_str()) {
                        return None;
                    }
                    let resolution = resolver.resolve_file(path, specifier).ok()?;
                    Some(ResolvedModuleRequest {
                        specifier: specifier.clone(),
                        resolved_requested_path: Arc::<OsStr>::from(resolution.path().as_os_str()),
                    })
                }),
            );
        }
        Ok((ResolvedModuleRecord { module_record, resolved_module_requests }, semantic, tokens))
    }
}

#[cfg(test)]
mod module_groups {
    use std::{ffi::OsStr, sync::Arc};

    use smallvec::SmallVec;

    use super::ModuleGroups;

    fn requests(path: &str) -> (Arc<OsStr>, SmallVec<[Vec<super::ResolvedModuleRequest>; 1]>) {
        (Arc::from(OsStr::new(path)), SmallVec::new())
    }

    #[test]
    fn push_assigns_ids_and_counts() {
        let mut groups = ModuleGroups::default();
        assert_eq!(groups.next_id(), 0);
        groups.push(4);
        assert_eq!(groups.next_id(), 1);
        groups.push(1);

        assert_eq!(groups.get_mut(0).entry_count, 4);
        assert_eq!(groups.get_mut(0).pending_module_count, 4);
        assert!(!groups.get_mut(0).finished);
        assert!(groups.get_mut(0).merged_into.is_none());
        assert_eq!(groups.get_mut(1).entry_count, 1);
        assert_eq!(groups.get_mut(1).pending_module_count, 1);
        assert_eq!(groups.find(0), 0);
        assert_eq!(groups.find(1), 1);
    }

    #[test]
    fn merge_accumulates_into_the_larger_group_and_zeroes_the_donor() {
        let mut groups = ModuleGroups::default();
        groups.push(2);
        groups.push(5);
        // Extra dependencies queued into group 1, distinct from its entry count.
        groups.get_mut(1).pending_module_count += 3;
        // Group 0 has more recorded modules, so it is the survivor even though it has fewer entries.
        groups.get_mut(0).module_paths_and_resolved_requests.push(requests("a.ts"));
        groups.get_mut(0).module_paths_and_resolved_requests.push(requests("b.ts"));
        groups.get_mut(1).module_paths_and_resolved_requests.push(requests("c.ts"));

        let root = groups.merge(0, 1);

        assert_eq!(root, 0);
        assert_eq!(groups.get_mut(0).entry_count, 7);
        assert_eq!(groups.get_mut(0).pending_module_count, 10);
        assert_eq!(groups.get_mut(0).module_paths_and_resolved_requests.len(), 3);
        assert!(groups.get_mut(0).merged_into.is_none());
        // `take` replaces the donor with `Default` before `merged_into` is set.
        assert_eq!(groups.get_mut(1).entry_count, 0);
        assert_eq!(groups.get_mut(1).pending_module_count, 0);
        assert!(groups.get_mut(1).module_paths_and_resolved_requests.is_empty());
        assert!(!groups.get_mut(1).finished);
        assert_eq!(groups.get_mut(1).merged_into, Some(0));
    }

    #[test]
    fn merge_into_larger_dependency_group_changes_group_id() {
        let mut groups = ModuleGroups::default();
        groups.push(2);
        groups.push(1);
        groups.get_mut(0).module_paths_and_resolved_requests.push(requests("a.ts"));
        // The dependency group has more recorded modules, so it becomes the root.
        groups.get_mut(1).module_paths_and_resolved_requests.push(requests("b.ts"));
        groups.get_mut(1).module_paths_and_resolved_requests.push(requests("c.ts"));
        groups.get_mut(1).pending_module_count += 2;

        let group_id = groups.merge_if_unfinished(0, 1);

        assert_eq!(group_id, 1);
        assert_eq!(groups.find(0), group_id);
        assert_eq!(groups.find(1), group_id);
        assert_eq!(groups.get_mut(group_id).entry_count, 3);
        assert_eq!(groups.get_mut(group_id).pending_module_count, 5);
        let paths: Vec<_> = groups
            .get_mut(group_id)
            .module_paths_and_resolved_requests
            .iter()
            .map(|(path, _)| path.as_ref())
            .collect();
        assert_eq!(paths, [OsStr::new("b.ts"), OsStr::new("c.ts"), OsStr::new("a.ts")]);
        assert!(groups.get_mut(group_id).merged_into.is_none());
        assert!(!groups.get_mut(group_id).finished);
        assert_eq!(groups.get_mut(0).merged_into, Some(group_id));
        assert_eq!(groups.get_mut(0).entry_count, 0);
        assert_eq!(groups.get_mut(0).pending_module_count, 0);
        assert!(groups.get_mut(0).module_paths_and_resolved_requests.is_empty());
    }

    #[test]
    fn find_compresses_a_merge_chain() {
        let mut groups = ModuleGroups::default();
        groups.push(1);
        groups.push(2);
        groups.push(4);

        // 2 is merged into 1, then 1 is merged into 0. 2's parent is still 1 until `find`.
        assert_eq!(groups.merge(1, 2), 1);
        assert_eq!(groups.merge(0, 1), 0);
        assert_eq!(groups.get_mut(2).merged_into, Some(1));
        assert_eq!(groups.get_mut(1).merged_into, Some(0));

        assert_eq!(groups.find(2), 0);
        assert_eq!(groups.get_mut(2).merged_into, Some(0));
        assert_eq!(groups.get_mut(1).merged_into, Some(0));
        assert_eq!(groups.find(0), 0);
        assert!(groups.get_mut(0).merged_into.is_none());
        assert_eq!(groups.get_mut(0).entry_count, 7);
        assert_eq!(groups.get_mut(1).entry_count, 0);
        assert_eq!(groups.get_mut(2).entry_count, 0);
    }

    #[test]
    fn finished_groups_are_not_merged() {
        let mut groups = ModuleGroups::default();
        groups.push(3);
        groups.push(4);
        groups.get_mut(0).finished = true;

        assert_eq!(groups.merge_if_unfinished(1, 0), 1);
        assert!(groups.get_mut(0).merged_into.is_none());
        assert_eq!(groups.get_mut(0).entry_count, 3);
        assert!(groups.get_mut(0).finished);
        assert!(groups.get_mut(1).merged_into.is_none());
        assert_eq!(groups.get_mut(1).entry_count, 4);

        // The same root is not merged with itself.
        assert_eq!(groups.merge_if_unfinished(1, 1), 1);
        assert_eq!(groups.get_mut(1).entry_count, 4);

        // Two unfinished groups still merge.
        groups.push(1);
        assert_eq!(groups.merge_if_unfinished(1, 2), 1);
        assert_eq!(groups.get_mut(2).merged_into, Some(1));
        assert_eq!(groups.get_mut(2).entry_count, 0);
        assert_eq!(groups.get_mut(1).entry_count, 5);
    }
}

#[cfg(test)]
mod import_graph_tests {
    use std::{ffi::OsStr, sync::Arc};

    use smallvec::SmallVec;

    use super::{
        ImportGraphState, ModuleResolvedRequests, ModulesByPath, ResolvedModuleRequest, link_group,
    };
    use crate::module_record::ModuleRecord;

    type Requests = Vec<(Arc<OsStr>, ModuleResolvedRequests)>;
    /// A file's path and the imports of each of its sections.
    type File<'a> = (&'a str, &'a [&'a [&'a str]]);

    /// Adds `files` to `modules`, one record per section. Specifiers are the targets' paths.
    fn add(modules: &ModulesByPath, files: &[File]) -> Requests {
        let mut requests = Vec::new();
        for &(path, sections) in files {
            let (mut records, mut resolved) = (SmallVec::new(), SmallVec::new());
            for imports in sections {
                let mut record = ModuleRecord::default();
                record.resolved_absolute_path.push(path);
                records.push(Arc::new(record));
                resolved.push(
                    imports
                        .iter()
                        .map(|&target| ResolvedModuleRequest {
                            specifier: target.into(),
                            resolved_requested_path: Arc::from(OsStr::new(target)),
                        })
                        .collect(),
                );
            }
            let path = Arc::<OsStr>::from(OsStr::new(path));
            modules.pin().insert(Arc::clone(&path), records);
            requests.push((path, resolved));
        }
        requests
    }

    fn record(modules: &ModulesByPath, path: &str, section: usize) -> Arc<ModuleRecord> {
        Arc::clone(&modules.pin().get(OsStr::new(path)).unwrap()[section])
    }

    #[test]
    fn sections_of_a_file_share_its_component() {
        let modules = ModulesByPath::default();
        // `a.vue` reaches `b.ts` only from its second section; `c.ts` is outside the cycle.
        let requests = add(
            &modules,
            &[("a.vue", &[&[], &["b.ts"]]), ("b.ts", &[&["a.vue"]]), ("c.ts", &[&["a.vue"]])],
        );
        link_group(&modules, requests, Some(&ImportGraphState::default()));
        let a = record(&modules, "a.vue", 0);
        let component = a.import_graph_component().unwrap();
        assert!(component.is_cyclic());
        assert!(record(&modules, "a.vue", 1).import_graph_component().unwrap().is_cyclic());
        assert!(!component.excludes_module(&record(&modules, "a.vue", 1)));
        assert!(!component.excludes_module(&record(&modules, "b.ts", 0)));
        let c = record(&modules, "c.ts", 0);
        assert!(!c.import_graph_component().unwrap().is_cyclic());
        assert!(component.excludes_module(&c));
    }

    #[test]
    fn earlier_groups_are_excluded_but_other_runs_and_unlabeled_links_are_not() {
        let modules = ModulesByPath::default();
        let state = ImportGraphState::default();
        link_group(
            &modules,
            add(&modules, &[("a.ts", &[&["b.ts"]]), ("b.ts", &[&["a.ts"]])]),
            Some(&state),
        );
        link_group(&modules, add(&modules, &[("c.ts", &[&["a.ts"]])]), Some(&state));
        let c = record(&modules, "c.ts", 0);
        let c = c.import_graph_component().unwrap();
        assert!(!c.is_cyclic());
        // Group-local IDs may collide, but a finished group never imports a later one.
        assert!(c.excludes_module(&record(&modules, "a.ts", 0)));

        let other_run = ModulesByPath::default();
        link_group(
            &other_run,
            add(&other_run, &[("a.ts", &[&[]])]),
            Some(&ImportGraphState::default()),
        );
        assert!(!c.excludes_module(&record(&other_run, "a.ts", 0)));

        let unlabeled = ModulesByPath::default();
        link_group(&unlabeled, add(&unlabeled, &[("a.ts", &[&["a.ts"]])]), None);
        let a = record(&unlabeled, "a.ts", 0);
        assert!(a.import_graph_component().is_none());
        assert_eq!(a.loaded_modules().len(), 1);
    }

    #[test]
    fn relinking_a_labeled_record_disables_the_whole_run() {
        let modules = ModulesByPath::default();
        let requests = add(&modules, &[("a.ts", &[&["b.ts"]]), ("b.ts", &[&["a.ts"]])]);
        link_group(&modules, requests, Some(&ImportGraphState::default()));
        assert!(record(&modules, "a.ts", 0).import_graph_component().is_some());
        drop(record(&modules, "b.ts", 0).write_loaded_modules());
        assert!(record(&modules, "a.ts", 0).import_graph_component().is_none());
    }

    #[test]
    fn path_equivalent_aliases_stop_labeling() {
        let mut state = ImportGraphState::default();
        assert!(state.register_path(&Arc::from(OsStr::new("dir/a.ts"))));
        assert!(state.register_path(&Arc::from(OsStr::new("dir/b.ts"))));
        // The same file under another spelling would become a second graph node.
        assert!(!state.register_path(&Arc::from(OsStr::new("dir/./a.ts"))));
    }
}

#[cfg(test)]
mod dynamic_imports {
    use std::{
        env,
        ffi::OsStr,
        path::{Path, PathBuf},
        sync::{Arc, mpsc},
    };

    use rustc_hash::FxHashMap;

    use super::{LintServiceOptions, OsFileSystem, Runtime};
    use crate::{
        AllowWarnDeny, ConfigStore, ConfigStoreBuilder, LintPlugins, Linter,
        external_plugin_store::ExternalPluginStore,
        rules::{RuleEnum, import::no_cycle::NoCycle, oxc::no_barrel_file::NoBarrelFile},
    };

    fn fixture(name: &str) -> PathBuf {
        env::current_dir().unwrap().join("fixtures/import").join(name)
    }

    fn runtime(builder: ConfigStoreBuilder) -> Runtime {
        let mut external_plugin_store = ExternalPluginStore::default();
        let config = builder.build(&mut external_plugin_store).unwrap();
        let linter = Linter::new(
            crate::LintOptions::default(),
            ConfigStore::new(config, FxHashMap::default(), external_plugin_store),
            None,
        );
        let cwd = env::current_dir().unwrap().join("fixtures/import");
        Runtime::new(linter, LintServiceOptions::new(cwd).with_cross_module(true))
    }

    fn loaded_path(runtime: &Runtime, entry: &Path, dependency: &Path) -> bool {
        let (tx_error, _rx) = mpsc::channel();
        runtime.run_test_source(
            &OsFileSystem,
            vec![Arc::<OsStr>::from(entry.as_os_str())],
            false,
            &tx_error,
        );
        runtime.modules_by_path.pin().contains_key(dependency.as_os_str())
    }

    fn loaded_dynamic_dependency(enable_no_cycle: bool) -> bool {
        let mut builder = ConfigStoreBuilder::empty().with_builtin_plugins(LintPlugins::IMPORT);
        if enable_no_cycle {
            builder =
                builder.with_rule(RuleEnum::ImportNoCycle(NoCycle::default()), AllowWarnDeny::Warn);
        }
        loaded_path(
            &runtime(builder),
            &fixture("cycles/dynamic/mixed-a.js"),
            &fixture("cycles/dynamic/mixed-b.js"),
        )
    }

    #[test]
    fn disabled_no_cycle_does_not_load_dynamic_only_dependencies() {
        assert!(!loaded_dynamic_dependency(false));
    }

    #[test]
    fn enabled_no_cycle_loads_dynamic_only_dependencies() {
        assert!(loaded_dynamic_dependency(true));
    }

    #[test]
    fn barrel_and_no_cycle_load_dynamic_only_dependencies() {
        let builder = ConfigStoreBuilder::empty()
            .with_builtin_plugins(LintPlugins::IMPORT | LintPlugins::OXC)
            .with_rule(RuleEnum::OxcNoBarrelFile(NoBarrelFile::default()), AllowWarnDeny::Warn)
            .with_rule(RuleEnum::ImportNoCycle(NoCycle::default()), AllowWarnDeny::Warn);
        assert!(loaded_path(
            &runtime(builder),
            &fixture("deep/a.js"),
            &fixture("deep/dynamic-extra.js"),
        ));
    }
}
