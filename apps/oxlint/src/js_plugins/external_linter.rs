use std::{
    collections::VecDeque,
    sync::{
        Arc, Condvar, LazyLock, Mutex, OnceLock,
        atomic::{AtomicU32, Ordering},
        mpsc::channel,
    },
    time::Duration,
};

use napi::{Status, bindgen_prelude::FnArgs, threadsafe_function::ThreadsafeFunctionCallMode};
use napi_derive::napi;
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

struct IdleQueue {
    queue: Mutex<VecDeque<usize>>,
    cvar: Condvar,
}

impl IdleQueue {
    fn new_with_main(capacity: usize) -> Self {
        let mut queue = VecDeque::with_capacity(capacity);
        queue.push_back(0);
        Self { queue: Mutex::new(queue), cvar: Condvar::new() }
    }

    fn pop(&self) -> usize {
        let mut q = self.queue.lock().unwrap();
        loop {
            if let Some(idx) = q.pop_front() {
                return idx;
            }
            q = self.cvar.wait(q).unwrap();
        }
    }

    fn push(&self, idx: usize) {
        let mut q = self.queue.lock().unwrap();
        q.push_back(idx);
        self.cvar.notify_one();
    }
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

struct ThreadPoolSession {
    worker_count: usize,
    callbacks: Vec<OnceLock<JsLintFileCb>>,
    caches: Vec<Mutex<LintFileBridgeCache>>,
    idle_queue: IdleQueue,
}

static NEXT_PLUGIN_SESSION_ID: AtomicU32 = AtomicU32::new(1);

static THREAD_SESSIONS: LazyLock<Mutex<FxHashMap<u32, Arc<ThreadPoolSession>>>> =
    LazyLock::new(|| Mutex::new(FxHashMap::default()));

/// Attach a `worker_threads` JS plugin worker callback to an active session.
///
/// # Errors
///
/// Returns an error if `session_id` is unknown, `worker_index` is out of bounds, or the slot is already attached.
///
/// # Panics
///
/// Panics if the internal session registry mutex is poisoned.
#[napi]
pub fn attach_plugin_thread_worker(
    session_id: u32,
    worker_index: u32,
    callback: JsLintFileCb,
) -> napi::Result<()> {
    let session = {
        let sessions = THREAD_SESSIONS.lock().unwrap();
        sessions
            .get(&session_id)
            .cloned()
            .ok_or_else(|| napi::Error::from_reason("Unknown plugin thread session"))?
    };
    let idx = worker_index as usize;
    if idx == 0 || idx >= session.worker_count {
        return Err(napi::Error::from_reason("Worker index out of bounds"));
    }
    session.callbacks[idx]
        .set(callback)
        .map_err(|_| napi::Error::from_reason("Thread worker already attached"))?;
    session.idle_queue.push(idx);
    Ok(())
}

/// Remove a registered plugin thread pool session on completion or early exit.
pub fn cleanup_plugin_thread_session(session_id: u32) {
    THREAD_SESSIONS.lock().unwrap().remove(&session_id);
}

/// Wrap JS callbacks as normal Rust functions, and create [`ExternalLinter`].
pub fn create_external_linter(
    load_plugin: JsLoadPluginCb,
    setup_rule_configs: JsSetupRuleConfigsCb,
    lint_file: JsLintFileCb,
    create_workspace: JsCreateWorkspaceCb,
    destroy_workspace: JsDestroyWorkspaceCb,
    active_workers: usize,
) -> (ExternalLinter, Option<u32>) {
    let worker_count = active_workers.clamp(1, 64);
    let mut main_lint_cb = Some(lint_file);

    let (session_id, thread_pool) = if worker_count >= 2 {
        let id = NEXT_PLUGIN_SESSION_ID.fetch_add(1, Ordering::Relaxed);
        assert!(id != 0, "Plugin thread session ID counter overflowed");
        let callbacks: Vec<OnceLock<JsLintFileCb>> =
            std::iter::repeat_with(OnceLock::new).take(worker_count).collect();
        let _ = callbacks[0].set(main_lint_cb.take().unwrap());
        let session = Arc::new(ThreadPoolSession {
            worker_count,
            callbacks,
            caches: std::iter::repeat_with(|| Mutex::new(LintFileBridgeCache::new()))
                .take(worker_count)
                .collect(),
            idle_queue: IdleQueue::new_with_main(worker_count),
        });
        THREAD_SESSIONS.lock().unwrap().insert(id, Arc::clone(&session));
        (Some(id), Some(session))
    } else {
        (None, None)
    };

    let rust_load_plugin = wrap_load_plugin(load_plugin, session_id.unwrap_or(0), worker_count);
    let rust_setup_rule_configs = wrap_setup_rule_configs(setup_rule_configs);
    let rust_lint_file = match thread_pool {
        None => wrap_lint_file_single(main_lint_cb.take().unwrap()),
        Some(ts) => wrap_lint_file_thread_pool(ts),
    };
    let rust_create_workspace = wrap_create_workspace(create_workspace);
    let rust_destroy_workspace = wrap_destroy_workspace(destroy_workspace);

    (
        ExternalLinter::new(
            rust_load_plugin,
            rust_setup_rule_configs,
            rust_lint_file,
            rust_create_workspace,
            rust_destroy_workspace,
        ),
        session_id,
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
fn wrap_load_plugin(
    cb: JsLoadPluginCb,
    session_id: u32,
    worker_count: usize,
) -> ExternalLinterLoadPluginCb {
    let worker_count_u32 = u32::try_from(worker_count).unwrap_or(1);
    Arc::new(Box::new(move |plugin_url, plugin_name, plugin_name_is_alias, workspace_uri| {
        let cb = &cb;
        let res = tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current().block_on(async move {
                cb.call_async(FnArgs::from((
                    plugin_url,
                    plugin_name,
                    plugin_name_is_alias,
                    workspace_uri,
                    session_id,
                    worker_count_u32,
                )))
                .await?
                .into_future()
                .await
            })
        });

        match res {
            Ok(json) => match serde_json::from_str(&json) {
                Ok(LoadPluginReturnValue::Success(result)) => Ok(result),
                Ok(LoadPluginReturnValue::Failure(err)) => Err(err),
                Err(err) => {
                    Err(format!("Failed to deserialize JSON returned by `loadPlugin`: {err}"))
                }
            },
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

        let status = cb.call_with_return_value(
            options_json,
            ThreadsafeFunctionCallMode::NonBlocking,
            move |result, _env| {
                let res = tx.send(result);
                debug_assert!(res.is_ok(), "Failed to send result of `setupRuleConfigs`");
                Ok(())
            },
        );

        if status == Status::Ok {
            match rx.recv() {
                Ok(Ok(None)) => Ok(()),
                Ok(Ok(Some(err))) => Err(err),
                Ok(Err(err)) => Err(format!("`setupRuleConfigs` threw an error: {err}")),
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

fn parse_lint_file_json(json: &str) -> Result<LintFileOutput, LintFileFailure> {
    match serde_json::from_str(json) {
        Ok(LintFileReturnValue::Success(output)) => Ok(output),
        Ok(LintFileReturnValue::Failure(failure)) => Err(failure),
        Err(err) => Err(format!("Failed to deserialize JSON returned by `lintFile`: {err}").into()),
    }
}

/// Wrap `lintFile` JS callback for single-isolate execution.
///
/// The returned function creates an `ArrayBuffer` referencing the memory of the given `Allocator`,
/// and passes it to JS side, unless the `Allocator`'s buffer has already been sent to JS.
///
/// Unlike `loadPlugin`, `lintFile` JS callback is not async. But `ThreadsafeFunction` executes the callback
/// on main JS thread, and therefore it may have to wait for a previous `lintFile` call to complete.
/// Use an `mpsc::channel` to wait for the result from JS side, and block current thread until `lintFile`
/// completes execution.
fn wrap_lint_file_single(cb: JsLintFileCb) -> ExternalLinterLintFileCb {
    let bridge_state = Mutex::new(LintFileBridgeCache::new());

    Arc::new(Box::new(
        move |file_path: String,
              external_rules: &ExternalRuleEntries,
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
                    Ok(Ok(None)) => Ok(LintFileOutput::default()),
                    Ok(Ok(Some(json))) => parse_lint_file_json(&json),
                    Ok(Err(err)) => Err(format!("`lintFile` threw an error: {err}").into()),
                    Err(err) => Err(format!("`lintFile` did not respond: {err}").into()),
                }
            } else {
                Err(format!("Failed to schedule `lintFile` callback: {status:?}").into())
            }
        },
    ))
}

/// Dispatch `lintFile` dynamically across idle `worker_threads` V8 isolates sharing fixed-size arenas.
fn wrap_lint_file_thread_pool(session: Arc<ThreadPoolSession>) -> ExternalLinterLintFileCb {
    Arc::new(Box::new(
        move |file_path: String,
              external_rules: &ExternalRuleEntries,
              rust_config_id: u32,
              settings_json: &str,
              globals_json: &str,
              collect_timings: bool,
              workspace_uri: Option<&str>,
              allocator: &Allocator| {
            let w_idx = session.idle_queue.pop();

            let Some(cb) = session.callbacks[w_idx].get() else {
                return Err(format!("JS thread worker {w_idx} did not attach").into());
            };

            let (tx, rx) = channel();
            let workspace_uri_owned = workspace_uri.map(str::to_owned);
            let session_for_cb = Arc::clone(&session);

            let status = {
                let mut cache = session.caches[w_idx].lock().unwrap();
                // SAFETY: `allocator` is a live fixed-size allocator exclusively accessed by worker `w_idx`
                // during `lintFile` (reading AST/source data and updating comment/token flags before `ChunkFooter`).
                let (buffer_id, buffer) = unsafe { cache.resolve_buffer(allocator) };
                let sent_new_buffer = buffer.is_some();
                let (rule_list_id, rule_ids_opt, options_ids_opt) =
                    cache.resolve_rule_list(external_rules);
                let (js_config_id, settings_opt, globals_opt) =
                    cache.resolve_config(rust_config_id, settings_json, globals_json);

                let status = cb.call_with_return_value(
                    FnArgs::from((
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
                    )),
                    ThreadsafeFunctionCallMode::NonBlocking,
                    move |result, _env| {
                        if !result.as_ref().is_err_and(|e| e.status != Status::PendingException) {
                            session_for_cb.idle_queue.push(w_idx);
                        }
                        let _ = tx.send(result);
                        Ok(())
                    },
                );
                if sent_new_buffer && status != Status::Ok {
                    cache.sent_buffers[buffer_id as usize] = 0;
                }
                status
            };

            if status == Status::Ok {
                match rx.recv() {
                    Ok(Ok(None)) => Ok(LintFileOutput::default()),
                    Ok(Ok(Some(json))) => parse_lint_file_json(&json),
                    Ok(Err(err)) => Err(format!("`lintFile` threw an error: {err}").into()),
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
