//! Transport between napi-rs `ThreadsafeFunction`s and plain Rust callback shapes;
//! no assembly logic (the napi `SessionServices` profiles live in `core::embed::services`).
//!
//! [`ExternalServices`] wraps the JS callbacks as `Arc<dyn Fn>`s (private `wrap_*` helpers), serving:
//! - [`ExternalServices::init`]: JS-side worker-pool setup
//! - [`ExternalServices::format_file`]: Whole-file delegation (`core::format`)
//! - the embed callback `Arc`s (`format_embedded_doc` / `sort_tailwindcss_classes`),
//!   consumed by the `core::embed::services` profiles

use std::sync::{Arc, RwLock};

use napi::{
    Status,
    bindgen_prelude::{FnArgs, Promise, block_on},
    threadsafe_function::ThreadsafeFunction,
};
use serde_json::Value;
use tracing::debug_span;

use crate::core::embed::{FormatEmbeddedDocWithConfigCallback, TailwindWithConfigCallback};

/// Callback function type for formatting whole files.
/// Takes (options, code) and returns formatted code or an error.
/// The `options` Value is owned and includes `parser` and `filepath` set by the caller.
pub type FormatFileWithConfigCallback =
    Arc<dyn Fn(Value, &str) -> Result<String, String> + Send + Sync>;

/// Type alias for the init external services callback function signature.
/// Takes num_threads as argument; signals JS to perform any one-time setup before formatting.
pub type JsInitExternalServicesCb = ThreadsafeFunction<
    // Input arguments
    FnArgs<(u32,)>, // (num_threads,)
    // Return type (what JS function returns)
    Promise<()>,
    // Arguments (repeated)
    FnArgs<(u32,)>,
    // Error status
    Status,
    // CalleeHandled
    false,
>;

/// Type alias for the callback function signature.
/// Takes (options, code) as arguments and returns a wrapped formatter result.
/// The `options` object includes `parser` and `filepath` fields set by Rust side.
pub type JsFormatFileCb = ThreadsafeFunction<
    // Input arguments
    FnArgs<(Value, String)>, // (options, code)
    // Return type (what JS function returns)
    Promise<Value>,
    // Arguments (repeated)
    FnArgs<(Value, String)>,
    // Error status
    Status,
    // CalleeHandled
    false,
>;

/// Type alias for the Doc-path callback function signature.
/// Takes (options, code) as arguments and returns a Doc JSON string or null on error.
/// The `options` object includes `parser` field set by Rust side.
pub type JsFormatEmbeddedDocCb = ThreadsafeFunction<
    // Input arguments
    FnArgs<(Value, String)>, // (options, code)
    // Return type (what JS function returns)
    Promise<Option<String>>,
    // Arguments (repeated)
    FnArgs<(Value, String)>,
    // Error status
    Status,
    // CalleeHandled
    false,
>;

/// Type alias for Tailwind class processing callback.
/// Takes (options, classes) and returns a sorted array, or a `{ ok: false, error }`
/// payload as data when the sort failed (the `filepath` is included in `options`).
pub type JsSortTailwindClassesCb = ThreadsafeFunction<
    FnArgs<(Value, Vec<String>)>, // Input: (options, classes)
    Promise<Value>,               // Return: promise of the tagged sort result
    FnArgs<(Value, Vec<String>)>,
    Status,
    false,
>;

/// Holds raw ThreadsafeFunctions wrapped in Option, so [`CleanupGuard`] can explicitly drop them.
///
/// Uses `RwLock` instead of `Mutex` for better performance:
/// the wrapper functions only read from the Option (common path).
#[derive(Clone)]
struct TsfnHandles {
    init: Arc<RwLock<Option<JsInitExternalServicesCb>>>,
    format_file: Arc<RwLock<Option<JsFormatFileCb>>>,
    format_embedded_doc: Arc<RwLock<Option<JsFormatEmbeddedDocCb>>>,
    sort_tailwind: Arc<RwLock<Option<JsSortTailwindClassesCb>>>,
}

/// Drops all ThreadsafeFunctions on drop, created by [`ExternalServices::cleanup_guard`].
///
/// `ExternalServices` itself does not do this on drop, since it is cloned and shared.
#[must_use]
pub struct CleanupGuard(TsfnHandles);

impl Drop for CleanupGuard {
    fn drop(&mut self) {
        let handles = &self.0;
        let _ = handles.init.write().unwrap().take();
        let _ = handles.format_file.write().unwrap().take();
        let _ = handles.format_embedded_doc.write().unwrap().take();
        let _ = handles.sort_tailwind.write().unwrap().take();
    }
}

/// Callback function type for init external services.
/// Takes num_threads.
type InitExternalServicesCallback = Arc<dyn Fn(usize) -> Result<(), String> + Send + Sync>;

/// Transport handle to the JS-side services (Prettier formatting, Tailwind sorting),
/// each wrapped as a plain Rust callback.
#[derive(Clone)]
pub struct ExternalServices {
    /// Handles to raw ThreadsafeFunctions for explicit cleanup
    handles: TsfnHandles,
    pub init: InitExternalServicesCallback,
    pub format_file: FormatFileWithConfigCallback,
    pub format_embedded_doc: FormatEmbeddedDocWithConfigCallback,
    pub sort_tailwindcss_classes: TailwindWithConfigCallback,
}

impl std::fmt::Debug for ExternalServices {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ExternalServices")
            .field("init", &"<callback>")
            .field("format_file", &"<callback>")
            .field("format_embedded_doc", &"<callback>")
            .field("sort_tailwindcss_classes", &"<callback>")
            .finish()
    }
}

impl ExternalServices {
    /// Create an [`ExternalServices`] from JS callbacks.
    ///
    /// The ThreadsafeFunctions are wrapped to allow
    /// explicit cleanup via [`Self::cleanup_guard`]. This prevents use-after-free
    /// crashes on Node.js exit when V8 cleans up global handles.
    pub fn new(
        format_file_cb: JsFormatFileCb,
        format_embedded_doc_cb: JsFormatEmbeddedDocCb,
        sort_tailwindcss_classes_cb: JsSortTailwindClassesCb,
    ) -> Self {
        // Wrap TSFNs in Arc<RwLock<Option<...>>> so they can be explicitly dropped
        let init_handle = Arc::new(RwLock::new(None));
        let format_file_handle = Arc::new(RwLock::new(Some(format_file_cb)));
        let format_embedded_doc_handle = Arc::new(RwLock::new(Some(format_embedded_doc_cb)));
        let sort_tailwind_handle = Arc::new(RwLock::new(Some(sort_tailwindcss_classes_cb)));

        // Create handles struct for cleanup
        let handles = TsfnHandles {
            init: Arc::clone(&init_handle),
            format_file: Arc::clone(&format_file_handle),
            format_embedded_doc: Arc::clone(&format_embedded_doc_handle),
            sort_tailwind: Arc::clone(&sort_tailwind_handle),
        };

        let rust_init = wrap_init_external_services(init_handle);
        let rust_format_file = wrap_format_file(format_file_handle);
        let rust_format_embedded_doc = wrap_format_embedded_doc(format_embedded_doc_handle);
        let rust_tailwind = wrap_sort_tailwind_classes(sort_tailwind_handle);
        Self {
            handles,
            init: rust_init,
            format_file: rust_format_file,
            format_embedded_doc: rust_format_embedded_doc,
            sort_tailwindcss_classes: rust_tailwind,
        }
    }

    /// Attach the init callback. Only paths that own a JS-side worker pool (CLI/LSP/Stdin) need this;
    /// the Node.js API path constructs without it and never calls [`Self::init`].
    pub fn with_init_cb(self, init_cb: JsInitExternalServicesCb) -> Self {
        *self.handles.init.write().unwrap() = Some(init_cb);
        self
    }

    /// Explicitly drop all ThreadsafeFunctions when the returned guard is dropped,
    /// to prevent use-after-free during V8 cleanup on Node.js exit.
    ///
    /// Bind it to a named variable (not `_`) at the top of a NAPI entry function,
    /// so the TSFNs are released on every return path while V8 handles are still valid.
    pub fn cleanup_guard(&self) -> CleanupGuard {
        CleanupGuard(self.handles.clone())
    }

    /// Initialize the JS-side services (worker pool) using the JS callback.
    pub fn init(&self, num_threads: usize) -> Result<(), String> {
        debug_span!("oxfmt::external::init", num_threads = num_threads)
            .in_scope(|| (self.init)(num_threads))
    }

    /// Format non-js file using the JS callback.
    /// The `options` Value should already have `parser` and `filepath` set by the caller.
    pub fn format_file(&self, options: Value, code: &str) -> Result<String, String> {
        (self.format_file)(options, code)
    }

    #[cfg(test)]
    pub fn dummy() -> Self {
        // Currently, LSP tests are implemented in Rust, while the external services rely on JS.
        // Therefore, just provides a dummy that consistently returns errors.
        Self {
            handles: TsfnHandles {
                init: Arc::new(RwLock::new(None)),
                format_file: Arc::new(RwLock::new(None)),
                format_embedded_doc: Arc::new(RwLock::new(None)),
                sort_tailwind: Arc::new(RwLock::new(None)),
            },
            init: Arc::new(|_| Err("Dummy init called".to_string())),
            format_file: Arc::new(|_, _| Err("Dummy format_file called".to_string())),
            format_embedded_doc: Arc::new(|_, _: &str| {
                Err("Dummy format_embedded_doc called".to_string())
            }),
            sort_tailwindcss_classes: Arc::new(|_, classes| Ok(classes)),
        }
    }
}

// ---

// NOTE: These methods are all wrapped by `block_on` to run the async JS calls in a blocking manner.
//
// Code running on a Tokio worker (inside `napi`'s `async` functions) must stay in `block_in_place()`
// for the whole time it blocks:
// - Calling `block_on` directly panics with nested async runtime access
// - Other blocking (e.g. `mpsc` recv) keeps the worker's core,
//   and tasks it waits on never run with a single worker
//
// `rayon` threads (Mode::Cli formatting) are separate from the `tokio` runtime, so they can call these directly.

/// Wrap JS `initExternalServices` callback as a normal Rust function.
fn wrap_init_external_services(
    cb_handle: Arc<RwLock<Option<JsInitExternalServicesCb>>>,
) -> InitExternalServicesCallback {
    Arc::new(move |num_threads: usize| {
        let guard = cb_handle.read().unwrap();
        let Some(cb) = guard.as_ref() else {
            return Err("JS callback unavailable (environment shutting down)".to_string());
        };
        #[expect(clippy::cast_possible_truncation)]
        let result = block_on(async {
            let status = cb.call_async(FnArgs::from((num_threads as u32,))).await;
            match status {
                Ok(promise) => match promise.await {
                    Ok(()) => Ok(()),
                    Err(err) => Err(err.reason),
                },
                Err(err) => Err(err.reason),
            }
        });
        drop(guard);
        result
    })
}

/// Wrap JS `formatFile` callback as a normal Rust function.
/// The `options` Value is received with `parser` and `filepath` already set by the caller.
fn wrap_format_file(
    cb_handle: Arc<RwLock<Option<JsFormatFileCb>>>,
) -> FormatFileWithConfigCallback {
    Arc::new(move |options: Value, code: &str| {
        let guard = cb_handle.read().unwrap();
        let Some(cb) = guard.as_ref() else {
            return Err("JS callback unavailable (environment shutting down)".to_string());
        };
        let result = block_on(async {
            let status = cb.call_async(FnArgs::from((options, code.to_string()))).await;
            match status {
                Ok(promise) => match promise.await {
                    Ok(result) => parse_format_file_result(result),
                    Err(err) => Err(err.reason),
                },
                Err(err) => Err(err.reason),
            }
        });
        drop(guard);
        result
    })
}

/// The `{ ok, code?, error? }` payload returned by the JS `formatFile` callback.
/// Recoverable formatter errors are passed as data instead of a rejected Promise,
/// so dropping a `napi::Error` never reaches `napi_reference_unref` during TSFN teardown.
#[derive(serde::Deserialize)]
struct FormatFileResult {
    ok: bool,
    code: Option<String>,
    error: Option<String>,
}

fn parse_format_file_result(result: Value) -> Result<String, String> {
    let result: FormatFileResult = serde_json::from_value(result)
        .map_err(|_| "File formatting returned an unexpected result".to_string())?;

    if result.ok {
        result.code.ok_or_else(|| "File formatting result missing `code`".to_string())
    } else {
        Err(result
            .error
            .filter(|error| !error.is_empty())
            .unwrap_or_else(|| "File formatting failed".to_string()))
    }
}

/// Wrap JS `formatEmbeddedDoc` callback as a normal Rust function.
/// The `options` Value is received with `parser` already set by the caller.
fn wrap_format_embedded_doc(
    cb_handle: Arc<RwLock<Option<JsFormatEmbeddedDocCb>>>,
) -> FormatEmbeddedDocWithConfigCallback {
    Arc::new(move |options: Value, code: &str| {
        let guard = cb_handle.read().unwrap();
        let Some(cb) = guard.as_ref() else {
            return Err("JS callback unavailable (environment shutting down)".to_string());
        };
        let result = block_on(async {
            let status = cb.call_async(FnArgs::from((options, code.to_string()))).await;
            match status {
                Ok(promise) => match promise.await {
                    Ok(Some(doc_json)) => Ok(doc_json),
                    Ok(None) => Err("Embedded doc formatting failed".to_string()),
                    // JS side never rejects; it returns `null` on error instead.
                    // `Err` here would only come from a napi-rs internal failure.
                    Err(err) => Err(err.reason),
                },
                Err(err) => Err(err.reason),
            }
        });
        drop(guard);
        result
    })
}

/// The `{ ok, classes?, error? }` payload returned by the JS `sortTailwindClasses` callback.
/// Recoverable failures (e.g. an unloadable Tailwind stylesheet) are passed as data
/// instead of a rejected Promise, like [`parse_format_file_result`]'s `formatFile` payload.
#[derive(serde::Deserialize)]
struct SortTailwindClassesResult {
    ok: bool,
    classes: Option<Vec<String>>,
    error: Option<String>,
}

fn parse_sort_tailwind_classes_result(result: Value) -> Result<Vec<String>, String> {
    let result: SortTailwindClassesResult = serde_json::from_value(result)
        .map_err(|_| "Tailwind class sorting returned an unexpected result".to_string())?;

    if result.ok {
        result.classes.ok_or_else(|| "Tailwind class sorting result missing `classes`".to_string())
    } else {
        Err(result
            .error
            .filter(|error| !error.is_empty())
            .unwrap_or_else(|| "Tailwind class sorting failed".to_string()))
    }
}

/// Wrap JS `sortTailwindClasses` callback as a normal Rust function.
fn wrap_sort_tailwind_classes(
    cb_handle: Arc<RwLock<Option<JsSortTailwindClassesCb>>>,
) -> TailwindWithConfigCallback {
    Arc::new(move |options: &Value, classes: Vec<String>| {
        let guard = cb_handle.read().unwrap();
        let Some(cb) = guard.as_ref() else {
            // Return original classes if callback unavailable
            return Ok(classes);
        };
        let result = block_on(async {
            let args = FnArgs::from((options.clone(), classes));
            match cb.call_async(args).await {
                Ok(promise) => match promise.await {
                    Ok(result) => parse_sort_tailwind_classes_result(result),
                    // JS side never rejects; recoverable failures arrive as `{ ok: false, error }` data.
                    // `Err` here would only come from a napi-rs internal failure.
                    Err(err) => Err(err.reason),
                },
                Err(err) => Err(err.reason),
            }
        });
        drop(guard);
        result
    })
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::{parse_format_file_result, parse_sort_tailwind_classes_result};

    #[test]
    fn parse_format_file_result_accepts_success_object() {
        let result = parse_format_file_result(json!({ "ok": true, "code": "formatted" }));
        assert_eq!(result, Ok("formatted".to_string()));
    }

    #[test]
    fn parse_format_file_result_preserves_error_message() {
        let result = parse_format_file_result(json!({ "ok": false, "error": "Unexpected token" }));
        assert_eq!(result, Err("Unexpected token".to_string()));
    }

    #[test]
    fn parse_format_file_result_falls_back_for_empty_error() {
        let result = parse_format_file_result(json!({ "ok": false, "error": "" }));
        assert_eq!(result, Err("File formatting failed".to_string()));
    }

    #[test]
    fn parse_format_file_result_rejects_unexpected_shape() {
        let result = parse_format_file_result(json!("formatted"));
        assert_eq!(result, Err("File formatting returned an unexpected result".to_string()));
    }

    #[test]
    fn parse_sort_tailwind_classes_result_accepts_success_object() {
        let result =
            parse_sort_tailwind_classes_result(json!({ "ok": true, "classes": ["a", "b"] }));
        assert_eq!(result, Ok(vec!["a".to_string(), "b".to_string()]));
    }

    #[test]
    fn parse_sort_tailwind_classes_result_preserves_error_message() {
        let result = parse_sort_tailwind_classes_result(json!({ "ok": false, "error": "ENOENT" }));
        assert_eq!(result, Err("ENOENT".to_string()));
    }

    #[test]
    fn parse_sort_tailwind_classes_result_falls_back_for_empty_error() {
        let result = parse_sort_tailwind_classes_result(json!({ "ok": false, "error": "" }));
        assert_eq!(result, Err("Tailwind class sorting failed".to_string()));
    }

    #[test]
    fn parse_sort_tailwind_classes_result_rejects_unexpected_shape() {
        // The pre-fix shape: a bare sorted array (or `null`) silently passed as success data.
        let null = parse_sort_tailwind_classes_result(Value::Null);
        assert_eq!(null, Err("Tailwind class sorting returned an unexpected result".to_string()));
        let bare = parse_sort_tailwind_classes_result(json!(["a"]));
        assert_eq!(bare, Err("Tailwind class sorting returned an unexpected result".to_string()));
    }
}
