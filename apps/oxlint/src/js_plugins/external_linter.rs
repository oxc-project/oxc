use std::{
    sync::{Arc, Mutex, mpsc::channel},
    time::Duration,
};

use napi::{Status, bindgen_prelude::FnArgs, threadsafe_function::ThreadsafeFunctionCallMode};
use rustc_hash::FxHashMap;
use serde::Deserialize;

use oxc_allocator::Allocator;
use oxc_linter::{
    AllowWarnDeny, ExternalLinter, ExternalLinterCreateWorkspaceCb,
    ExternalLinterDestroyWorkspaceCb, ExternalLinterLintFileCb, ExternalLinterLoadPluginCb,
    ExternalLinterSetupRuleConfigsCb, ExternalOptionsId, ExternalRuleId, LintFileFailure,
    LintFileOutput, LoadPluginResult,
};
use oxc_napi::raw_transfer::RawTransferBuffer;

use crate::run::{
    JsCreateWorkspaceCb, JsDestroyWorkspaceCb, JsLintFileCb, JsLoadPluginCb, JsSetupRuleConfigsCb,
};

/// Wrap JS callbacks as normal Rust functions, and create [`ExternalLinter`].
pub fn create_external_linter(
    load_plugin: JsLoadPluginCb,
    setup_rule_configs: JsSetupRuleConfigsCb,
    lint_file: JsLintFileCb,
    create_workspace: JsCreateWorkspaceCb,
    destroy_workspace: JsDestroyWorkspaceCb,
) -> ExternalLinter {
    let rust_load_plugin = wrap_load_plugin(load_plugin);
    let rust_setup_rule_configs = wrap_setup_rule_configs(setup_rule_configs);
    let rust_lint_file = wrap_lint_file(lint_file);
    let rust_create_workspace = wrap_create_workspace(create_workspace);
    let rust_destroy_workspace = wrap_destroy_workspace(destroy_workspace);

    ExternalLinter::new(
        rust_load_plugin,
        rust_setup_rule_configs,
        rust_lint_file,
        rust_create_workspace,
        rust_destroy_workspace,
    )
}

/// Result returned by `loadPlugin` JS callback.
#[derive(Clone, Debug, Deserialize)]
pub enum LoadPluginReturnValue {
    Success(LoadPluginResult),
    Failure(String),
}

/// Wrap `loadPlugin` JS callback as a normal Rust function.
///
/// The JS-side function is async. The returned Rust function blocks the current thread
/// until the `Promise` returned by the JS function resolves.
///
/// The returned function will panic if called outside of a Tokio runtime.
fn wrap_load_plugin(cb: JsLoadPluginCb) -> ExternalLinterLoadPluginCb {
    Arc::new(Box::new(move |plugin_url, plugin_name, plugin_name_is_alias, workspace_uri| {
        let cb = &cb;
        let res = tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current().block_on(async move {
                cb.call_async(FnArgs::from((
                    plugin_url,
                    plugin_name,
                    plugin_name_is_alias,
                    workspace_uri,
                )))
                .await?
                .into_future()
                .await
            })
        });

        match res {
            // `loadPlugin` returns JSON string if plugin loaded successfully, or an error occurred
            Ok(json) => match serde_json::from_str(&json) {
                // Plugin loaded successfully
                Ok(LoadPluginReturnValue::Success(result)) => Ok(result),
                // Error occurred on JS side
                Ok(LoadPluginReturnValue::Failure(err)) => Err(err),
                // Invalid JSON - should be impossible, because we control serialization on JS side
                Err(err) => {
                    Err(format!("Failed to deserialize JSON returned by `loadPlugin`: {err}"))
                }
            },
            // `loadPlugin` threw an error - should be impossible because `loadPlugin` is wrapped in try-catch
            Err(err) => Err(format!("`loadPlugin` threw an error: {err}")),
        }
    }))
}

/// Wrap `setupRuleConfigs` JS callback as a normal Rust function.
///
/// The JS-side `setupRuleConfigs` function is synchronous, but it's wrapped in a `ThreadsafeFunction`,
/// so cannot be called synchronously. Use an `mpsc::channel` to wait for the result from JS side,
/// and block current thread until `setupRuleConfigs` completes execution.
fn wrap_setup_rule_configs(cb: JsSetupRuleConfigsCb) -> ExternalLinterSetupRuleConfigsCb {
    Arc::new(Box::new(move |options_json: String| {
        let (tx, rx) = channel();

        // Send data to JS
        let status = cb.call_with_return_value(
            options_json,
            ThreadsafeFunctionCallMode::NonBlocking,
            move |result, _env| {
                // This call cannot fail, because `rx.recv()` below blocks until it receives a message.
                // This closure is a `FnOnce`, so it can't be called more than once, so only 1 message can be sent.
                // Therefore, `rx` cannot be dropped before this call.
                let res = tx.send(result);
                debug_assert!(res.is_ok(), "Failed to send result of `setupRuleConfigs`");
                Ok(())
            },
        );

        if status == Status::Ok {
            match rx.recv() {
                // Setup succeeded
                Ok(Ok(None)) => Ok(()),
                // Setup failed
                Ok(Ok(Some(err))) => Err(err),
                // `setupRuleConfigs` threw an error - should be impossible because it should be infallible
                Ok(Err(err)) => Err(format!("`setupRuleConfigs` threw an error: {err}")),
                // Sender "hung up" - should be impossible because closure passed to `call_with_return_value`
                // takes ownership of the sender `tx`. Unless NAPI-RS drops the closure without calling it,
                // `tx.send()` always happens before `tx` is dropped.
                Err(err) => Err(format!("`setupRuleConfigs` did not respond: {err}")),
            }
        } else {
            Err(format!("Failed to schedule `setupRuleConfigs` callback: {status:?}"))
        }
    }))
}

/// Result returned by `lintFile` JS callback.
#[derive(Clone, Debug, Deserialize)]
pub enum LintFileReturnValue {
    Success(LintFileOutput),
    Failure(LintFileFailure),
}

type ExternalRuleEntries = Arc<[(ExternalRuleId, ExternalOptionsId, AllowWarnDeny)]>;

const MAX_BRIDGE_CACHE_ENTRIES: u32 = 512;

struct LintFileBridgeCache {
    sent_buffers: Vec<usize>,
    sent_configs: FxHashMap<u32, u32>,
    next_js_config_id: u32,
    rule_lists: FxHashMap<usize, (u32, ExternalRuleEntries)>,
    next_rule_list_id: u32,
}

impl LintFileBridgeCache {
    fn new() -> Self {
        Self {
            sent_buffers: Vec::new(),
            sent_configs: FxHashMap::default(),
            next_js_config_id: 1,
            rule_lists: FxHashMap::default(),
            next_rule_list_id: 1,
        }
    }

    /// Track which fixed-size allocator block address is currently bound to `buffers[bufferId]` on
    /// the target JS isolate, and acquire a [`RawTransferBuffer`] only when that slot does not yet
    /// point to this block.
    ///
    /// # SAFETY
    ///
    /// - `allocator` must have been created via `FixedSizeAllocator` (`Allocator::new_fixed_size`).
    /// - The returned [`RawTransferBuffer`] must not be converted into an `Allocator`.
    unsafe fn resolve_buffer(&mut self, allocator: &Allocator) -> (u32, Option<RawTransferBuffer>) {
        // SAFETY: Caller guarantees `allocator` was created via `Allocator::new_fixed_size`.
        let buffer_id = unsafe { allocator.fixed_size_id() };
        // SAFETY: Caller guarantees `allocator` was created via `Allocator::new_fixed_size`.
        let block_addr = unsafe { allocator.fixed_size_block_ptr() }.addr().get();
        let idx = buffer_id as usize;
        if self.sent_buffers.get(idx).copied() == Some(block_addr) {
            return (buffer_id, None);
        }
        if idx >= self.sent_buffers.len() {
            self.sent_buffers.resize(idx + 1, 0);
        }
        self.sent_buffers[idx] = block_addr;
        // SAFETY: Caller guarantees `allocator` was created via `Allocator::new_fixed_size`,
        // and that the returned `RawTransferBuffer` is never converted into an `Allocator`.
        let buffer = unsafe { RawTransferBuffer::acquire(allocator) };
        (buffer_id, Some(buffer))
    }

    fn resolve_rule_list(
        &mut self,
        external_rules: &ExternalRuleEntries,
    ) -> (u32, Option<Vec<u32>>, Option<Vec<u32>>) {
        if Arc::strong_count(external_rules) <= 1 {
            let rule_ids = external_rules.iter().map(|&(r, _, _)| r.raw()).collect();
            let options_ids = external_rules.iter().map(|&(_, o, _)| o.raw()).collect();
            return (0, Some(rule_ids), Some(options_ids));
        }
        let ptr_key = Arc::as_ptr(external_rules).cast::<()>() as usize;
        if let Some(&(id, _)) = self.rule_lists.get(&ptr_key) {
            return (id, None, None);
        }
        if self.next_rule_list_id > MAX_BRIDGE_CACHE_ENTRIES {
            self.rule_lists.clear();
            self.next_rule_list_id = 1;
        }
        let id = self.next_rule_list_id;
        self.next_rule_list_id += 1;
        let rule_ids = external_rules.iter().map(|&(r, _, _)| r.raw()).collect();
        let options_ids = external_rules.iter().map(|&(_, o, _)| o.raw()).collect();
        self.rule_lists.insert(ptr_key, (id, Arc::clone(external_rules)));
        (id, Some(rule_ids), Some(options_ids))
    }

    fn resolve_config(
        &mut self,
        rust_config_id: u32,
        settings_json: &str,
        globals_json: &str,
    ) -> (u32, Option<String>, Option<String>) {
        if rust_config_id == 0 {
            return (0, Some(settings_json.to_owned()), Some(globals_json.to_owned()));
        }
        if let Some(&js_id) = self.sent_configs.get(&rust_config_id) {
            return (js_id, None, None);
        }
        if self.next_js_config_id > MAX_BRIDGE_CACHE_ENTRIES {
            self.sent_configs.clear();
            self.next_js_config_id = 1;
        }
        let js_id = self.next_js_config_id;
        self.next_js_config_id += 1;
        self.sent_configs.insert(rust_config_id, js_id);
        (js_id, Some(settings_json.to_owned()), Some(globals_json.to_owned()))
    }
}

/// Wrap `lintFile` JS callback as a normal Rust function.
///
/// The returned function creates an `ArrayBuffer` referencing the memory of the given `Allocator`,
/// and passes it to JS side, unless the `Allocator`'s buffer has already been sent to JS.
///
/// Unlike `loadPlugin`, `lintFile` JS callback is not async. But `ThreadsafeFunction` executes the callback
/// on main JS thread, and therefore it may have to wait for a previous `lintFile` call to complete.
/// Use an `mpsc::channel` to wait for the result from JS side, and block current thread until `lintFile`
/// completes execution.
fn wrap_lint_file(cb: JsLintFileCb) -> ExternalLinterLintFileCb {
    let bridge_state = Mutex::new(LintFileBridgeCache::new());

    Arc::new(Box::new(
        move |file_path: String,
              external_rules: &Arc<[(ExternalRuleId, ExternalOptionsId, AllowWarnDeny)]>,
              rust_config_id: u32,
              settings_json: &str,
              globals_json: &str,
              collect_timings: bool,
              workspace_uri: Option<&str>,
              allocator: &Allocator| {
            let (tx, rx) = channel();
            let workspace_uri_owned = workspace_uri.map(str::to_owned);

            let status = {
                let mut guard = bridge_state.lock().unwrap();
                // SAFETY: This function is only called when an `ExternalLinter` exists.
                // When that is the case, the `AllocatorPool` used to create `Allocator`s is created with
                // `AllocatorPool::new_fixed_size`, so all `Allocator`s are created via `FixedSizeAllocator`.
                // `buffer` is only passed to JS as an argument of `lintFile`, never converted into an `Allocator`.
                let (buffer_id, buffer) = unsafe { guard.resolve_buffer(allocator) };
                let sent_new_buffer = buffer.is_some();
                let (rule_list_id, rule_ids_opt, options_ids_opt) =
                    guard.resolve_rule_list(external_rules);
                let (js_config_id, settings_opt, globals_opt) =
                    guard.resolve_config(rust_config_id, settings_json, globals_json);

                let args = FnArgs::from((
                    file_path,
                    buffer_id,
                    buffer,
                    rule_list_id,
                    rule_ids_opt,
                    options_ids_opt,
                    js_config_id,
                    settings_opt,
                    globals_opt,
                    collect_timings,
                    workspace_uri_owned,
                ));
                // Enqueue while holding `guard` so buffer bindings and cache IDs arrive on the JS FIFO queue in order.
                let status = cb.call_with_return_value(
                    args,
                    ThreadsafeFunctionCallMode::NonBlocking,
                    move |result, _env| {
                        let _ = tx.send(result);
                        Ok(())
                    },
                );
                if sent_new_buffer && status != Status::Ok {
                    guard.sent_buffers[buffer_id as usize] = 0;
                }
                status
            };

            if status == Status::Ok {
                match rx.recv() {
                    // `lintFile` returns `null` if no diagnostics reported, and no error occurred
                    Ok(Ok(None)) => Ok(LintFileOutput::default()),
                    // `lintFile` returns JSON string if diagnostics reported, or an error occurred
                    Ok(Ok(Some(json))) => {
                        match serde_json::from_str(&json) {
                            // Linting succeeded
                            Ok(LintFileReturnValue::Success(output)) => Ok(output),
                            // Error occurred on JS side
                            Ok(LintFileReturnValue::Failure(failure)) => Err(failure),
                            // JSON deserialization failure.
                            // Possible if rule produces fixes/suggestions with out of range offsets.
                            Err(err) => Err(format!(
                                "Failed to deserialize JSON returned by `lintFile`: {err}"
                            )
                            .into()),
                        }
                    }
                    // `lintFile` threw an error - should be impossible because `lintFile` is wrapped in try-catch
                    Ok(Err(err)) => Err(format!("`lintFile` threw an error: {err}").into()),
                    // Sender "hung up". This happens if NAPI-RS drops the closure passed to `call_with_return_value`
                    // without calling it, which it does if converting the arguments to JS values fails
                    // (e.g. the JS runtime does not support external `ArrayBuffer`s).
                    // In that case, NAPI-RS also raises an uncaught exception on JS side.
                    Err(err) => Err(format!("`lintFile` did not respond: {err}").into()),
                }
            } else {
                Err(format!("Failed to schedule `lintFile` callback: {status:?}").into())
            }
        },
    ))
}

/// Wrap `createWorkspace` JS callback as a normal Rust function.
///
/// The JS-side function is async. The returned Rust function blocks the current thread
/// until the `Promise` returned by the JS function resolves.
///
/// The returned function will panic if called outside of a Tokio runtime.
fn wrap_create_workspace(cb: JsCreateWorkspaceCb) -> ExternalLinterCreateWorkspaceCb {
    Arc::new(Box::new(move |workspace_uri| {
        let cb = &cb;
        let res = tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current()
                .block_on(async move { cb.call_async(workspace_uri).await?.into_future().await })
        });

        match res {
            // `createWorkspace` completed successfully
            Ok(()) => Ok(()),
            // `createWorkspace` threw an error
            Err(err) => Err(format!("`createWorkspace` threw an error: {err}")),
        }
    }))
}

/// Wrap `destroyWorkspace` JS callback as a normal Rust function.
///
/// The JS-side `destroyWorkspace` function is synchronous, but it's wrapped in a `ThreadsafeFunction`,
/// so cannot be called synchronously. Use an `mpsc::channel` to wait for the result from JS side.
///
/// Uses a timeout to prevent indefinite blocking during shutdown, which can cause issues
/// in multi-root workspace scenarios where multiple workspaces are being destroyed concurrently.
fn wrap_destroy_workspace(cb: JsDestroyWorkspaceCb) -> ExternalLinterDestroyWorkspaceCb {
    Arc::new(Box::new(move |workspace_uri| {
        let (tx, rx) = channel();

        // Send data to JS
        let status = cb.call_with_return_value(
            workspace_uri,
            ThreadsafeFunctionCallMode::NonBlocking,
            move |result, _env| {
                // Ignore send errors - the receiver may have timed out
                let _ = tx.send(result);
                Ok(())
            },
        );

        if status == Status::Ok {
            // Use a timeout to prevent blocking indefinitely during shutdown.
            // If JS side doesn't respond within the timeout, we proceed with shutdown anyway.
            match rx.recv_timeout(Duration::from_secs(5)) {
                // Destroying workspace succeeded
                Ok(Ok(()))
                // Timeout or sender dropped - proceed with shutdown
                | Err(_) => Ok(()),
                // `destroyWorkspace` threw an error
                Ok(Err(err)) => Err(format!("`destroyWorkspace` threw an error: {err}")),
            }
        } else {
            Err(format!("Failed to schedule `destroyWorkspace` callback: {status:?}"))
        }
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(
        all(miri, not(any(target_os = "linux", target_os = "windows", target_os = "android"))),
        ignore = "Miri does not support allocations aligned on 2 GiB"
    )]
    fn resolve_buffer_caches_by_block_address_and_resends_on_pool_recreation() {
        let mut cache = LintFileBridgeCache::new();
        let alloc_a = Allocator::new_fixed_size(0).unwrap();

        // First dispatch for `(buffer_id = 0, alloc_a)` acquires and sends the buffer.
        // SAFETY: `alloc_a` was created with `Allocator::new_fixed_size`, and the returned
        // `RawTransferBuffer` is never converted into an `Allocator`.
        let (id_1, buf_1) = unsafe { cache.resolve_buffer(&alloc_a) };
        assert_eq!(id_1, 0);
        assert!(buf_1.is_some());

        // Subsequent dispatch for the same block returns `None`.
        // SAFETY: As above.
        let (id_2, buf_2) = unsafe { cache.resolve_buffer(&alloc_a) };
        assert_eq!(id_2, 0);
        assert!(buf_2.is_none());

        // A second fixed-size allocator with the same `buffer_id = 0` (e.g. a recreated or second
        // `FixedSizeAllocatorPool` while JS still holds `buf_1`) has a distinct block address and must re-send.
        let alloc_b = Allocator::new_fixed_size(0).unwrap();
        // SAFETY: `alloc_b` was created with `Allocator::new_fixed_size`.
        let (id_3, buf_3) = unsafe { cache.resolve_buffer(&alloc_b) };
        assert_eq!(id_3, 0);
        assert!(buf_3.is_some());

        drop((alloc_a, buf_1, alloc_b, buf_3));
    }
}
