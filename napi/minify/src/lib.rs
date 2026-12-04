#![expect(clippy::needless_pass_by_value)]

use std::{collections::BTreeMap, mem, path::PathBuf};

use napi::{Either, Task, bindgen_prelude::AsyncTask};
use napi_derive::napi;

use oxc_codegen::Codegen;
use oxc_minifier::{Minifier, MinifierOptions};
use oxc_napi::{NapiSource, OxcError};
use oxc_sourcemap::napi::SourceMap;
use oxc_span::SourceType;

mod options;
pub use options::*;

#[cfg(all(
    feature = "allocator",
    not(any(
        target_arch = "arm",
        target_os = "android",
        target_os = "freebsd",
        target_os = "windows",
        target_family = "wasm"
    ))
))]
#[global_allocator]
static ALLOC: mimalloc_safe::MiMalloc = mimalloc_safe::MiMalloc;

#[derive(Default)]
#[napi(object)]
pub struct MinifyResult {
    pub code: String,
    pub map: Option<SourceMap>,
    pub errors: Vec<OxcError>,
    /// Legal comments extracted from the source code.
    /// Only populated when `codegen.legalComments` is `"linked"` or `"external"`.
    pub legal_comments: Vec<String>,
    /// Updated property-name cache sorted by original name. Present when `mangleProps` ran on a
    /// parse without errors.
    #[napi(ts_type = "Record<string, string | false>")]
    pub mangle_cache: Option<BTreeMap<String, Either<String, bool>>>,
}

/// Async task for [`minify`].
pub struct MinifyTask {
    /// File path.
    filename: String,
    /// Source text. `None` if `compute` has run.
    source: Option<NapiSource>,
    /// Options. `None` if no options provided, or if `compute` has run.
    options: Option<MinifyOptions>,
}

#[napi]
impl Task for MinifyTask {
    type JsValue = MinifyResult;
    type Output = MinifyResult;

    fn compute(&mut self) -> napi::Result<MinifyResult> {
        // Move all data out of the task, so it's dropped here on worker thread
        let filename = mem::take(&mut self.filename);
        let mut napi_source = self.source.take().expect("`compute` called more than once");
        let mut options = self.options.take();
        Ok(minify_impl(&filename, &mut napi_source, &mut options))
    }

    fn resolve(&mut self, _: napi::Env, result: MinifyResult) -> napi::Result<MinifyResult> {
        Ok(result)
    }
}

/// Minify, asynchronously on a separate thread.
///
/// Note: This function can be slower than `minifySync`,
/// due to the overhead of running on another thread.
///
/// @param filename - Name of the file being minified.
/// @param sourceText - Source code
/// @param options - Minification options. See {@link MinifyOptions}.
/// @returns A `Promise` that resolves to an object containing the minified code, source map,
///   and any errors that occurred.
#[napi]
pub fn minify(
    filename: String,
    #[napi(ts_arg_type = "string")] source_text: NapiSource,
    options: Option<MinifyOptions>,
) -> AsyncTask<MinifyTask> {
    AsyncTask::new(MinifyTask { filename, source: Some(source_text), options })
}

/// Minify, synchronously on current thread.
///
/// @param filename - Name of the file being minified.
/// @param sourceText - Source code
/// @param options - Minification options. See {@link MinifyOptions}.
/// @returns An object containing the minified code, source map, and any errors that occurred.
#[napi]
pub fn minify_sync(
    filename: String,
    #[napi(ts_arg_type = "string")] mut source_text: NapiSource,
    mut options: Option<MinifyOptions>,
) -> MinifyResult {
    minify_impl(&filename, &mut source_text, &mut options)
}

/// Parse the source in `napi_source`, minify it, and generate code.
///
/// `options` are the options as passed in from JS.
/// If `None`, default options are used, and are written into `options` in place.
///
/// `options` is `&mut Option<MinifyOptions>`, not an owned `Option<MinifyOptions>`, to avoid
/// copying the options. This function has 2 callers, so it's unlikely to be inlined into them,
/// and passing the options by value would mean copying them on the stack.
/// It's `&mut` so that the default options have somewhere to be written to.
fn minify_impl(
    filename: &str,
    napi_source: &mut NapiSource,
    options: &mut Option<MinifyOptions>,
) -> MinifyResult {
    use oxc_codegen::CodegenOptions;

    let options = &*options.get_or_insert_default();

    let mut minifier_options = match MinifierOptions::try_from(options) {
        Ok(options) => options,
        Err(error) => {
            // Options error is not an error in the source text, so don't produce a codeframe
            return MinifyResult { errors: vec![OxcError::new(error)], ..MinifyResult::default() };
        }
    };

    let source_type = SourceType::from_path(filename).unwrap_or_default();
    let source_type = match options.module {
        Some(true) => source_type.with_module(true),
        Some(false) => source_type.with_script(true),
        None => source_type,
    };

    let source = napi_source.source(source_type);
    let allocator = source.allocator();
    let parser_ret = source.parse();
    if !parser_ret.diagnostics.is_empty() {
        // A recovered AST may be incomplete, so skip property mangling and its cache.
        minifier_options.mangle_properties = None;
    }
    let mut program = parser_ret.program;
    let source_text = program.source_text;

    let minifier_ret = Minifier::new(minifier_options).minify(allocator, &mut program);
    let scoping = minifier_ret.scoping;
    let class_private_mappings = minifier_ret.class_private_mappings;
    let mangle_cache = parser_ret
        .diagnostics
        .is_empty()
        .then(|| minifier_ret.property_mangle_cache.map(to_napi_mangle_cache))
        .flatten();

    let mut codegen_options = match &options.codegen {
        // Need to remove all comments.
        Some(Either::A(false)) => CodegenOptions { minify: false, ..CodegenOptions::minify() },
        None | Some(Either::A(true)) => CodegenOptions::minify(),
        Some(Either::B(o)) => match o.to_codegen_options() {
            Ok(opts) => opts,
            Err(error) => {
                // Options error is not an error in the source text, so don't produce a codeframe
                return MinifyResult {
                    errors: vec![OxcError::new(error)],
                    ..MinifyResult::default()
                };
            }
        },
    };

    let sourcemap = oxc_napi::Sourcemap::resolve(options.sourcemap.as_ref());
    if sourcemap.enabled {
        codegen_options.source_map_path = Some(PathBuf::from(&filename));
        codegen_options.source_map_scopes = sourcemap.scopes;
    }

    let ret = Codegen::new()
        .with_options(codegen_options)
        .with_scoping(scoping)
        .with_private_member_mappings(class_private_mappings)
        .build(&program);

    let legal_comments =
        ret.legal_comments.iter().map(|c| c.span.source_text(source_text).to_string()).collect();

    MinifyResult {
        code: ret.code,
        map: ret.map.map(oxc_sourcemap::napi::SourceMap::from),
        errors: OxcError::from_diagnostics(filename, source_text, parser_ret.diagnostics),
        legal_comments,
        mangle_cache,
    }
}

fn to_napi_mangle_cache(
    cache: oxc_minifier::ManglePropertyCache,
) -> BTreeMap<String, Either<String, bool>> {
    cache
        .into_iter()
        .map(|(original, target)| {
            let value = target.map_or(Either::B(false), |target| Either::A(target.to_string()));
            (original.to_string(), value)
        })
        .collect()
}
