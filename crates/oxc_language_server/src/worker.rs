use std::{path::Path, sync::Arc};

use rustc_hash::{FxHashMap, FxHashSet};
use serde_json::json;
use tokio::sync::{Mutex, RwLock};
use tower_lsp_server::{
    gen_lsp_types::{
        BaseUri, CodeActionResponse, Diagnostic, DidChangeWatchedFilesRegistrationOptions,
        FileEvent, FileSystemWatcher, GlobPattern, Registration, RelativePattern, TextEdit,
        Unregistration, Uri, WatchKind, WorkspaceEdit,
    },
    jsonrpc::ErrorCode,
};
use tracing::debug;

use crate::{
    CodeActionParams, LanguageId, TextDocument, ToolRestartChanges,
    capabilities::DiagnosticMode,
    file_system::LSPFileSystem,
    tool::{ClientMessage, DiagnosticCancelToken, DiagnosticResult, Tool, ToolBuilder},
};

/// Error returned when running diagnostics via [`WorkspaceWorker`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiagnosticRunError {
    /// The diagnostic run was cancelled by the client or superseded by a newer document version.
    Cancelled,
    /// Running the underlying tool failed with an error message.
    Failed(String),
}

struct InFlightDiagnostic {
    lock: Arc<Mutex<()>>,
    active_cancel: Option<Arc<DiagnosticCancelToken>>,
}

impl Default for InFlightDiagnostic {
    fn default() -> Self {
        Self { lock: Arc::new(Mutex::new(())), active_cancel: None }
    }
}

struct OwnedTextDocument {
    uri: Uri,
    language_id: LanguageId,
    text: Option<Arc<str>>,
    version: Option<i32>,
}

struct CancelOnDrop(Arc<DiagnosticCancelToken>);

impl Drop for CancelOnDrop {
    fn drop(&mut self) {
        self.0.cancel();
    }
}

pub struct WorkerToolChangeResult {
    /// Diagnostic reports that need to be revalidated
    pub diagnostics: Option<Vec<(Uri, Vec<Diagnostic>)>>,
    /// New watchers that need to be registered
    pub new_watchers: Vec<Registration>,
    /// Watchers that need to be unregistered
    pub removed_watchers: Vec<Unregistration>,
    /// Optional messages to be sent to the client, e.g., for misconfiguration
    pub client_messages: Vec<ClientMessage>,
}

/// A worker that manages the individual tool for a specific workspace
/// and returns back the results of the running tool.
///
/// Each worker is responsible for a specific root URI and configures the tool's `cwd` to that root URI.
/// The [`WorkerManager`](crate::worker_manager::WorkerManager) is responsible to target the correct worker for a given file URI.
pub struct WorkspaceWorker {
    root_uri: Uri,
    tool: Arc<RwLock<Option<Box<dyn Tool>>>>,
    builder: Arc<dyn ToolBuilder>,
    // Initialized options from the client
    // If None, the worker has not been initialized yet
    pub(crate) options: Mutex<Option<serde_json::Value>>,

    // Whether the client is in diagnostic pull mode / push mode, or not supporting diagnostics at all
    diagnostic_mode: DiagnosticMode,
    // Keep track of published diagnostics to clear them on shutdown (only in push mode)
    published_diagnostics: Mutex<FxHashSet<Uri>>,
    // Per-URI serialization and cancellation for in-flight diagnostic runs
    in_flight_diagnostics: std::sync::Mutex<FxHashMap<Uri, InFlightDiagnostic>>,
}

impl WorkspaceWorker {
    /// Create a new workspace worker.
    /// This will not start any programs, use [`start_worker`](Self::start_worker) for that.
    /// Depending on the client, we need to request the workspace configuration in `initialized` request.
    pub fn new(
        root_uri: Uri,
        builder: Arc<dyn ToolBuilder>,
        diagnostic_mode: DiagnosticMode,
    ) -> Self {
        Self {
            root_uri,
            tool: Arc::new(RwLock::new(None)),
            builder,
            options: Mutex::new(None),
            diagnostic_mode,
            published_diagnostics: Mutex::new(FxHashSet::default()),
            in_flight_diagnostics: std::sync::Mutex::new(FxHashMap::default()),
        }
    }

    /// Get the root URI of the worker
    pub fn get_root_uri(&self) -> &Uri {
        &self.root_uri
    }

    /// Start all programs (linter, formatter) for the worker.
    /// This should be called after the client has sent the workspace configuration.
    ///
    /// Returns messages to be sent to the client.
    pub async fn start_worker(&self, options: serde_json::Value) -> Vec<ClientMessage> {
        let result = self.builder.build(&self.root_uri, options.clone());
        *self.tool.write().await = Some(result.tool);

        *self.options.lock().await = Some(options);

        result.client_messages
    }

    /// Initialize file system watchers for the workspace.
    /// These watchers are used to watch for changes in the lint configuration files.
    /// The returned watchers will be registered to the client.
    pub async fn init_watchers(&self) -> Option<Registration> {
        // clone the options to avoid locking the mutex
        let options_json = { self.options.lock().await.clone().unwrap_or_default() };

        let patterns = self.tool.read().await.as_ref()?.get_watcher_patterns(options_json);
        if patterns.is_empty() {
            None
        } else {
            Some(registration_watcher_id(&self.root_uri, patterns))
        }
    }

    /// Check if the worker needs to be initialized with options
    pub async fn needs_init_options(&self) -> bool {
        self.options.lock().await.is_none()
    }

    /// Remove all internal cache for the given URI, if any.
    pub async fn remove_uri_cache(&self, uri: &Uri) {
        if let Some(tool) = self.tool.read().await.as_ref() {
            tool.remove_uri_cache(uri);
        }
    }

    /// Cancel any in-flight diagnostic run for the given URI.
    ///
    /// # Panics
    /// Panics if the internal in-flight diagnostics mutex is poisoned.
    pub fn cancel_diagnostics(&self, uri: &Uri) {
        let mut map =
            self.in_flight_diagnostics.lock().expect("in_flight_diagnostics mutex poisoned");
        if let Some(entry) = map.get_mut(uri)
            && let Some(cancel) = entry.active_cancel.take()
        {
            cancel.cancel();
        }
    }

    /// Common aggregator for tool-provided diagnostics.
    async fn collect_diagnostics_with<F>(
        &self,
        document: TextDocument<'_>,
        run: F,
    ) -> Result<Vec<(Uri, Vec<Diagnostic>)>, DiagnosticRunError>
    where
        F: Fn(&dyn Tool, TextDocument, &DiagnosticCancelToken) -> DiagnosticResult
            + Send
            + Sync
            + 'static,
    {
        let owned = OwnedTextDocument {
            uri: document.uri.clone(),
            language_id: document.language_id,
            text: document.text,
            version: document.version,
        };

        let my_cancel = Arc::new(DiagnosticCancelToken::new());
        let uri_lock = {
            let mut map =
                self.in_flight_diagnostics.lock().expect("in_flight_diagnostics mutex poisoned");
            let entry = map.entry(owned.uri.clone()).or_default();
            if let Some(prev_cancel) = entry.active_cancel.replace(Arc::clone(&my_cancel)) {
                prev_cancel.cancel();
            }
            Arc::clone(&entry.lock)
        };
        let _cancel_on_drop = CancelOnDrop(Arc::clone(&my_cancel));

        let _uri_guard = uri_lock.lock().await;
        if my_cancel.is_cancelled() {
            return Err(DiagnosticRunError::Cancelled);
        }

        let tool_guard = Arc::clone(&self.tool).read_owned().await;
        if tool_guard.is_none() {
            return Ok(Vec::new());
        }
        if my_cancel.is_cancelled() {
            return Err(DiagnosticRunError::Cancelled);
        }

        let cancel_in_task = Arc::clone(&my_cancel);
        let join_res = tokio::task::spawn_blocking(move || {
            let Some(tool) = tool_guard.as_deref() else {
                return Ok(Vec::new());
            };
            if cancel_in_task.is_cancelled() {
                return Ok(Vec::new());
            }
            let doc = TextDocument {
                uri: &owned.uri,
                language_id: owned.language_id,
                text: owned.text,
                version: owned.version,
            };
            run(tool, doc, &cancel_in_task)
        })
        .await;

        if my_cancel.is_cancelled() {
            return Err(DiagnosticRunError::Cancelled);
        }

        let diagnostics = match join_res {
            Ok(Ok(diags)) => diags,
            Ok(Err(err)) => return Err(DiagnosticRunError::Failed(err)),
            Err(join_err) => return Err(DiagnosticRunError::Failed(join_err.to_string())),
        };

        // In push mode, keep track of published diagnostics to clear them on shutdown
        if self.diagnostic_mode == DiagnosticMode::Push {
            self.published_diagnostics
                .lock()
                .await
                .extend(diagnostics.iter().map(|(uri, _)| uri.clone()));
        }

        Ok(diagnostics)
    }

    /// Run different tools to collect diagnostics, returning [`DiagnosticRunError::Cancelled`] on cancellation.
    ///
    /// # Errors
    /// Returns [`DiagnosticRunError::Cancelled`] if cancelled, or [`DiagnosticRunError::Failed`] on tool error.
    pub async fn run_diagnostic_cancellable(
        &self,
        document: TextDocument<'_>,
    ) -> Result<Vec<(Uri, Vec<Diagnostic>)>, DiagnosticRunError> {
        self.collect_diagnostics_with(document, |tool, document, cancel| {
            tool.run_diagnostic_cancellable(document, cancel)
        })
        .await
    }

    /// Run different tools to collect diagnostics on change, returning [`DiagnosticRunError::Cancelled`] on cancellation.
    ///
    /// # Errors
    /// Returns [`DiagnosticRunError::Cancelled`] if cancelled, or [`DiagnosticRunError::Failed`] on tool error.
    pub async fn run_diagnostic_on_change_cancellable(
        &self,
        document: TextDocument<'_>,
    ) -> Result<Vec<(Uri, Vec<Diagnostic>)>, DiagnosticRunError> {
        self.collect_diagnostics_with(document, |tool, document, cancel| {
            tool.run_diagnostic_on_change_cancellable(document, cancel)
        })
        .await
    }

    /// Run different tools to collect diagnostics on save, returning [`DiagnosticRunError::Cancelled`] on cancellation.
    ///
    /// # Errors
    /// Returns [`DiagnosticRunError::Cancelled`] if cancelled, or [`DiagnosticRunError::Failed`] on tool error.
    pub async fn run_diagnostic_on_save_cancellable(
        &self,
        document: TextDocument<'_>,
    ) -> Result<Vec<(Uri, Vec<Diagnostic>)>, DiagnosticRunError> {
        self.collect_diagnostics_with(document, |tool, document, cancel| {
            tool.run_diagnostic_on_save_cancellable(document, cancel)
        })
        .await
    }

    /// Run different tools to collect diagnostics.
    ///
    /// # Errors
    /// When calling `Tool::run_diagnostic` results into an error.
    pub async fn run_diagnostic(
        &self,
        document: TextDocument<'_>,
    ) -> Result<Vec<(Uri, Vec<Diagnostic>)>, String> {
        match self.run_diagnostic_cancellable(document).await {
            Ok(diags) => Ok(diags),
            Err(DiagnosticRunError::Cancelled) => Ok(Vec::new()),
            Err(DiagnosticRunError::Failed(err)) => Err(err),
        }
    }

    /// Run different tools to collect diagnostics on change.
    ///
    /// # Errors
    /// When calling `Tool::run_diagnostic_on_change` results into an error.
    pub async fn run_diagnostic_on_change(
        &self,
        document: TextDocument<'_>,
    ) -> Result<Vec<(Uri, Vec<Diagnostic>)>, String> {
        match self.run_diagnostic_on_change_cancellable(document).await {
            Ok(diags) => Ok(diags),
            Err(DiagnosticRunError::Cancelled) => Ok(Vec::new()),
            Err(DiagnosticRunError::Failed(err)) => Err(err),
        }
    }

    /// Run different tools to collect diagnostics on save.
    ///
    /// # Errors
    /// When calling `Tool::run_diagnostic_on_save` results into an error.
    pub async fn run_diagnostic_on_save(
        &self,
        document: TextDocument<'_>,
    ) -> Result<Vec<(Uri, Vec<Diagnostic>)>, String> {
        match self.run_diagnostic_on_save_cancellable(document).await {
            Ok(diags) => Ok(diags),
            Err(DiagnosticRunError::Cancelled) => Ok(Vec::new()),
            Err(DiagnosticRunError::Failed(err)) => Err(err),
        }
    }

    /// Format a file with the current formatter
    /// - If the file is not formattable or is ignored, an empty vector is returned
    /// - If the file is formattable, but no changes are made, an empty vector is returned
    /// - If a tool error occurs, an Err is returned
    ///
    /// # Errors
    /// When calling `Tool::run_format` results into an error.
    pub async fn format_file(&self, document: TextDocument<'_>) -> Result<Vec<TextEdit>, String> {
        let tool_guard = self.tool.read().await;
        let Some(tool) = tool_guard.as_ref() else {
            return Ok(Vec::new());
        };

        tool.run_format(document)
    }

    /// Shutdown the worker and return any necessary changes to be made after shutdown.
    /// This includes clearing diagnostics and unregistering file watchers.
    pub async fn shutdown(
        &self,
    ) -> (
        // The URIs that need to have their diagnostics removed after shutdown
        Vec<Uri>,
        // Watchers that need to be unregistered
        Vec<Unregistration>,
    ) {
        let uris_to_clear_diagnostics =
            self.published_diagnostics.lock().await.drain().collect::<Vec<Uri>>();
        let mut watchers_to_unregister = Vec::new();

        self.builder.shutdown(&self.root_uri);
        watchers_to_unregister.push(unregistration_watcher_id(&self.root_uri));

        (uris_to_clear_diagnostics, watchers_to_unregister)
    }

    /// Get code actions or commands for the given request.
    /// It calls all tools and collects their code actions or commands.
    pub async fn get_code_actions_or_commands(
        &self,
        params: CodeActionParams,
    ) -> Vec<CodeActionResponse> {
        let mut actions = Vec::new();
        if let Some(tool) = self.tool.read().await.as_ref() {
            actions.extend(tool.get_code_actions_or_commands(params));
        }
        actions
    }

    /// Handle file changes that are watched by the client
    /// At the moment, this only handles changes to lint configuration files
    /// When a change is detected, the linter is refreshed and all diagnostics are revalidated
    pub async fn did_change_watched_files(
        &self,
        file_event: &FileEvent,
        needs_diagnostic_refresh: &mut bool,
        file_system: Option<&LSPFileSystem>,
    ) -> WorkerToolChangeResult {
        // Scope the first lock so it is dropped before the second lock
        let options = {
            let options_guard = self.options.lock().await;
            options_guard.clone().unwrap_or_default()
        };

        self.handle_tool_changes(file_system, needs_diagnostic_refresh, move |tool, builder| {
            tool.handle_watched_file_change(builder, &file_event.uri, &self.root_uri, options)
        })
        .await
    }

    /// Handle server configuration changes from the client
    ///
    /// # Panics
    /// Panics if the root URI cannot be converted to a file path.
    pub async fn did_change_configuration(
        &self,
        changed_options_json: serde_json::Value,
        needs_diagnostic_refresh: &mut bool,
        file_system: Option<&LSPFileSystem>,
    ) -> WorkerToolChangeResult {
        // Scope the first lock so it is dropped before the second lock
        let old_options = {
            let options_guard = self.options.lock().await;
            options_guard.clone().unwrap_or_default()
        };
        debug!(
            "
        configuration changed:
        incoming: {changed_options_json:?}
        current: {old_options:?}
        "
        );

        let result = self
            .handle_tool_changes(file_system, needs_diagnostic_refresh, |tool, builder| {
                tool.handle_configuration_change(
                    builder,
                    &self.root_uri,
                    &old_options,
                    changed_options_json.clone(),
                )
            })
            .await;

        {
            let mut options_guard = self.options.lock().await;
            *options_guard = Some(changed_options_json);
        }

        result
    }

    /// Common implementation for handling tool changes that may result in
    /// diagnostics updates, watcher registrations/unregistrations, and tool replacement
    async fn handle_tool_changes<F>(
        &self,
        file_system: Option<&LSPFileSystem>,
        needs_diagnostic_refresh: &mut bool,
        change_handler: F,
    ) -> WorkerToolChangeResult
    where
        F: FnOnce(&mut Box<dyn Tool>, &dyn ToolBuilder) -> ToolRestartChanges,
    {
        let mut registrations = vec![];
        let mut unregistrations = vec![];
        let mut diagnostics: Option<Vec<(Uri, Vec<Diagnostic>)>> = None;

        let mut tools = self.tool.write().await;
        let Some(tool) = tools.as_mut() else {
            // No tool to update, return early
            return WorkerToolChangeResult {
                diagnostics: None,
                new_watchers: registrations,
                removed_watchers: unregistrations,
                client_messages: Vec::new(), // TODO: Should we return a message to the client if the tool is not initialized?
            };
        };
        let change = change_handler(tool, self.builder.as_ref());

        if let Some(patterns) = change.watch_patterns {
            unregistrations.push(unregistration_watcher_id(&self.root_uri));
            if !patterns.is_empty() {
                registrations.push(registration_watcher_id(&self.root_uri, patterns));
            }
        }
        if let Some(replaced_tool) = change.tool {
            *tool = replaced_tool;
            *needs_diagnostic_refresh = true;

            let Some(file_system) = file_system else {
                return WorkerToolChangeResult {
                    diagnostics: None,
                    new_watchers: registrations,
                    removed_watchers: unregistrations,
                    client_messages: change.client_messages,
                };
            };

            for uri in file_system.keys() {
                let document = file_system.get_document(&uri);
                let Ok(mut reports) = tool.run_diagnostic(document) else {
                    // If diagnostics could not be run, skip this URI, but continue with others
                    // TODO: Should we aggregate errors instead? One by one, or all together?
                    continue;
                };
                if !reports.is_empty() {
                    if let Some(existing_diagnostics) = &mut diagnostics {
                        existing_diagnostics.append(&mut reports);
                    } else {
                        diagnostics = Some(reports);
                    }
                }
            }
        }

        WorkerToolChangeResult {
            diagnostics,
            new_watchers: registrations,
            removed_watchers: unregistrations,
            client_messages: change.client_messages,
        }
    }

    /// Execute a command for the workspace.
    ///
    /// # Errors
    /// Returns `ErrorCode` when the command is not found or could not be executed.
    pub async fn execute_command(
        &self,
        command: &str,
        arguments: Vec<serde_json::Value>,
    ) -> Result<Option<WorkspaceEdit>, ErrorCode> {
        let tool_guard = self.tool.read().await;
        let Some(tool) = tool_guard.as_ref() else {
            return Ok(None);
        };
        tool.execute_command(command, arguments)
    }
}

/// Create an unregistration for a file system watcher
fn unregistration_watcher_id(root_uri: &Uri) -> Unregistration {
    Unregistration {
        id: format!("watcher-{root_uri}"),
        method: "workspace/didChangeWatchedFiles".to_string(),
    }
}

/// Create a registration for a file system watcher for the given patterns
fn registration_watcher_id(root_uri: &Uri, patterns: Vec<String>) -> Registration {
    Registration {
        id: format!("watcher-{root_uri}"),
        method: "workspace/didChangeWatchedFiles".to_string(),
        register_options: Some(json!(DidChangeWatchedFilesRegistrationOptions {
            watchers: patterns
                .into_iter()
                .map(|pattern| {
                    let glob_pattern = if Path::new(&pattern).is_absolute() {
                        GlobPattern::Pattern(pattern)
                    } else {
                        GlobPattern::RelativePattern(RelativePattern {
                            base_uri: BaseUri::Uri(root_uri.clone()),
                            pattern,
                        })
                    };
                    FileSystemWatcher {
                        glob_pattern,
                        kind: Some(WatchKind::Custom(7)), // created, deleted, changed
                    }
                })
                .collect::<Vec<_>>(),
        })),
    }
}

#[cfg(test)]
mod tests {
    use std::{str::FromStr, sync::Arc};
    use tower_lsp_server::{
        gen_lsp_types::{
            CodeActionContext, CodeActionResponse, FileChangeType, FileEvent, Message, MessageType,
            Range, Uri,
        },
        jsonrpc::ErrorCode,
    };

    #[cfg(unix)]
    use tower_lsp_server::gen_lsp_types::{DidChangeWatchedFilesRegistrationOptions, GlobPattern};

    use crate::{
        ClientMessage, CodeActionParams, LanguageId, TextDocument, ToolBuilder,
        capabilities::DiagnosticMode,
        file_system::LSPFileSystem,
        tests::{FAKE_COMMAND, FakeToolBuilder},
        worker::WorkspaceWorker,
    };

    fn create_builder() -> Arc<dyn ToolBuilder> {
        Arc::new(FakeToolBuilder::default()) as Arc<dyn ToolBuilder>
    }

    #[test]
    fn test_get_root_uri() {
        let worker = WorkspaceWorker::new(
            Uri::from_str("file:///root/").unwrap(),
            create_builder(),
            DiagnosticMode::None,
        );

        assert_eq!(worker.get_root_uri(), &Uri::from_str("file:///root/").unwrap());
    }

    #[tokio::test]
    async fn test_needs_init_options() {
        let worker = WorkspaceWorker::new(
            Uri::from_str("file:///root/").unwrap(),
            create_builder(),
            DiagnosticMode::None,
        );
        assert!(worker.needs_init_options().await);
        worker.start_worker(serde_json::Value::Null).await;
        assert!(!worker.needs_init_options().await);
    }

    #[tokio::test]
    async fn test_init_watchers() {
        // with one watcher
        let worker = WorkspaceWorker::new(
            Uri::from_str("file:///root/").unwrap(),
            create_builder(),
            DiagnosticMode::None,
        );
        worker.start_worker(serde_json::Value::Null).await;
        let registration = worker.init_watchers().await;
        assert!(registration.is_some());
        let registration = registration.unwrap();
        assert_eq!(registration.id, "watcher-file:///root/");

        // with no watchers
        let worker_no_watchers = WorkspaceWorker::new(
            Uri::from_str("file:///root/").unwrap(),
            create_builder(),
            DiagnosticMode::None,
        );
        worker_no_watchers.start_worker(serde_json::json!({"some_option": true})).await;
        let registration_no_watchers = worker_no_watchers.init_watchers().await;
        assert!(registration_no_watchers.is_none());
    }

    #[test]
    #[cfg(unix)]
    fn test_registration_watcher_absolute_pattern() {
        let root_uri = Uri::from_str("file:///root/").unwrap();
        let registration =
            super::registration_watcher_id(&root_uri, vec!["/etc/**/*.json".to_string()]);

        let register_options = registration.register_options.unwrap();
        let options: DidChangeWatchedFilesRegistrationOptions =
            serde_json::from_value(register_options).unwrap();

        assert_eq!(options.watchers.len(), 1);
        match &options.watchers[0].glob_pattern {
            GlobPattern::Pattern(pattern) => assert_eq!(pattern, "/etc/**/*.json"),
            GlobPattern::RelativePattern(_) => {
                panic!("Expected absolute glob to be encoded as GlobPattern::Pattern")
            }
        }
    }

    #[tokio::test]
    async fn test_execute_command() {
        let worker = WorkspaceWorker::new(
            Uri::from_str("file:///root/").unwrap(),
            create_builder(),
            DiagnosticMode::None,
        );
        worker.start_worker(serde_json::Value::Null).await;

        // Test command not found
        let result = worker.execute_command("unknown.command", vec![]).await;
        assert!(result.is_err());
        assert_eq!(result.err().unwrap(), ErrorCode::InvalidParams);

        // Test command found but no arguments
        let result = worker.execute_command(FAKE_COMMAND, vec![]).await;
        assert!(result.is_ok());
        assert!(result.ok().unwrap().is_none());

        // Test command found with arguments
        let result = worker.execute_command(FAKE_COMMAND, vec![serde_json::Value::Null]).await;
        assert!(result.is_ok());
        assert!(result.ok().unwrap().is_some());
    }

    #[tokio::test]
    async fn test_watched_files_change_notification() {
        let worker = WorkspaceWorker::new(
            Uri::from_str("file:///root/").unwrap(),
            create_builder(),
            DiagnosticMode::None,
        );
        worker.start_worker(serde_json::Value::Null).await;

        let fs = LSPFileSystem::default();
        fs.set(
            Uri::from_str("file:///root/diagnostics.config").unwrap(),
            "hello world".to_string(),
        );
        let mut needs_diagnostic_refresh = false;

        let result = worker
            .did_change_watched_files(
                &FileEvent {
                    uri: Uri::from_str("file:///root/unknown.file").unwrap(),
                    kind: FileChangeType::Changed,
                },
                &mut needs_diagnostic_refresh,
                Some(&fs),
            )
            .await;

        // Since FakeToolBuilder does not know about "unknown.file", no diagnostics or registrations are expected
        assert!(result.diagnostics.is_none());
        assert_eq!(result.new_watchers.len(), 0); // No new registrations expected
        assert_eq!(result.removed_watchers.len(), 0); // No unregistrations expected
        assert!(!needs_diagnostic_refresh); // No need to refresh diagnostics

        let result = worker
            .did_change_watched_files(
                &FileEvent {
                    uri: Uri::from_str("file:///root/watcher.config").unwrap(),
                    kind: FileChangeType::Changed,
                },
                &mut needs_diagnostic_refresh,
                Some(&fs),
            )
            .await;

        // Since FakeToolBuilder knows about "watcher.config", registrations are expected
        assert!(result.diagnostics.is_none());
        assert_eq!(result.removed_watchers.len(), 1); // One unregistration expected
        assert_eq!(result.removed_watchers[0].id, "watcher-file:///root/");
        assert_eq!(result.new_watchers.len(), 1); // One new registration expected
        assert_eq!(result.new_watchers[0].id, "watcher-file:///root/");
        assert!(!needs_diagnostic_refresh); // No need to refresh diagnostics

        let result = worker
            .did_change_watched_files(
                &FileEvent {
                    uri: Uri::from_str("file:///root/tool.config").unwrap(),
                    kind: FileChangeType::Changed,
                },
                &mut needs_diagnostic_refresh,
                Some(&fs),
            )
            .await;

        // Because we passed a file system that knows about "diagnostics.config", diagnostics are expected
        assert!(result.diagnostics.is_some());
        assert_eq!(result.diagnostics.unwrap().len(), 1); // One diagnostic report expected
        assert_eq!(result.new_watchers.len(), 0); // No new registrations expected
        assert_eq!(result.removed_watchers.len(), 0); // No unregistrations expected
        assert!(needs_diagnostic_refresh); // Need to refresh diagnostics

        needs_diagnostic_refresh = false;
        let result = worker
            .did_change_watched_files(
                &FileEvent {
                    uri: Uri::from_str("file:///root/tool.config").unwrap(),
                    kind: FileChangeType::Changed,
                },
                &mut needs_diagnostic_refresh,
                None,
            )
            .await;

        // No file system passed, so no diagnostics expected
        assert!(result.diagnostics.is_none());
        assert_eq!(result.new_watchers.len(), 0); // No new registrations expected
        assert_eq!(result.removed_watchers.len(), 0); // No unregistrations expected
        assert!(needs_diagnostic_refresh); // Need to refresh diagnostics
    }

    #[tokio::test]
    async fn test_did_change_configuration() {
        let worker = WorkspaceWorker::new(
            Uri::from_str("file:///root/").unwrap(),
            create_builder(),
            DiagnosticMode::None,
        );
        worker.start_worker(serde_json::json!({"some_option": true})).await;

        let fs = LSPFileSystem::default();
        fs.set(
            Uri::from_str("file:///root/diagnostics.config").unwrap(),
            "hello world".to_string(),
        );
        let mut needs_diagnostic_refresh = false;

        let result = worker
            .did_change_configuration(
                serde_json::json!({"some_option": false}),
                &mut needs_diagnostic_refresh,
                Some(&fs),
            )
            .await;

        // Since FakeToolBuilder does not change anything based on configuration, no diagnostics or registrations are expected
        assert!(result.diagnostics.is_none());
        assert_eq!(result.new_watchers.len(), 0); // No new registrations expected
        assert_eq!(result.removed_watchers.len(), 0); // No unregistrations expected
        assert!(!needs_diagnostic_refresh); // No need to refresh diagnostics

        let result = worker
            .did_change_configuration(
                serde_json::json!(2),
                &mut needs_diagnostic_refresh,
                Some(&fs),
            )
            .await;

        // Since FakeToolBuilder changes watcher patterns based on configuration, registrations are expected
        assert!(result.diagnostics.is_none());
        assert_eq!(result.removed_watchers.len(), 1); // One unregistration expected
        assert_eq!(result.removed_watchers[0].id, "watcher-file:///root/");
        assert_eq!(result.new_watchers.len(), 1); // One new registration expected
        assert_eq!(result.new_watchers[0].id, "watcher-file:///root/");
        assert!(!needs_diagnostic_refresh); // No need to refresh diagnostics

        let result = worker
            .did_change_configuration(
                serde_json::json!(3),
                &mut needs_diagnostic_refresh,
                Some(&fs),
            )
            .await;

        // Since FakeToolBuilder changes diagnostics based on configuration, diagnostics are expected
        assert!(result.diagnostics.is_some());
        assert_eq!(result.diagnostics.unwrap().len(), 1); // One diagnostic report expected
        assert_eq!(result.new_watchers.len(), 0); // No new registrations expected
        assert_eq!(result.removed_watchers.len(), 0); // No unregistrations expected
        assert!(needs_diagnostic_refresh); // Need to refresh diagnostics
    }

    #[tokio::test]
    async fn test_client_message_on_configuration_change() {
        let worker = WorkspaceWorker::new(
            Uri::from_str("file:///root/").unwrap(),
            create_builder(),
            DiagnosticMode::None,
        );
        worker.start_worker(serde_json::Value::Null).await;

        let mut needs_diagnostic_refresh = false;
        let result = worker
            .did_change_configuration(serde_json::json!(4), &mut needs_diagnostic_refresh, None)
            .await;

        assert!(result.diagnostics.is_none());
        assert_eq!(result.new_watchers.len(), 0);
        assert_eq!(result.removed_watchers.len(), 0);
        assert!(!needs_diagnostic_refresh);
        assert_eq!(
            result.client_messages,
            vec![ClientMessage {
                message: "Fake misconfiguration message".to_string(),
                r#type: MessageType::Warning,
            }]
        );
    }

    #[tokio::test]
    async fn test_client_message_on_watched_file_change() {
        let worker = WorkspaceWorker::new(
            Uri::from_str("file:///root/").unwrap(),
            create_builder(),
            DiagnosticMode::None,
        );
        worker.start_worker(serde_json::Value::Null).await;

        let mut needs_diagnostic_refresh = false;
        let result = worker
            .did_change_watched_files(
                &FileEvent {
                    uri: Uri::from_str("file:///root/misconfiguration.config").unwrap(),
                    kind: FileChangeType::Changed,
                },
                &mut needs_diagnostic_refresh,
                None,
            )
            .await;

        assert!(result.diagnostics.is_none());
        assert_eq!(result.new_watchers.len(), 0);
        assert_eq!(result.removed_watchers.len(), 0);
        assert!(!needs_diagnostic_refresh);
        assert_eq!(
            result.client_messages,
            vec![ClientMessage {
                message: "Fake misconfiguration message".to_string(),
                r#type: MessageType::Warning,
            }]
        );
    }

    #[tokio::test]
    async fn test_code_action_collection() {
        let worker = WorkspaceWorker::new(
            Uri::from_str("file:///root/").unwrap(),
            create_builder(),
            DiagnosticMode::None,
        );
        worker.start_worker(serde_json::Value::Null).await;

        let actions = worker
            .get_code_actions_or_commands(CodeActionParams {
                uri: Uri::from_str("file:///root/file.js").unwrap(),
                range: Range::default(),
                context: CodeActionContext::default(),
                document_version: None,
            })
            .await;

        assert_eq!(actions.len(), 0);

        let actions = worker
            .get_code_actions_or_commands(CodeActionParams {
                uri: Uri::from_str("file:///root/code_action.config").unwrap(),
                range: Range::default(),
                context: CodeActionContext::default(),
                document_version: None,
            })
            .await;

        assert_eq!(actions.len(), 1);
        if let CodeActionResponse::CodeAction(action) = &actions[0] {
            assert_eq!(action.title, "Code Action title");
        } else {
            panic!("Expected CodeAction");
        }
    }

    #[tokio::test]
    async fn test_run_diagnostic() {
        let worker = WorkspaceWorker::new(
            Uri::from_str("file:///root/").unwrap(),
            create_builder(),
            DiagnosticMode::None,
        );
        let uri = Uri::from_str("file:///root/diagnostics.config").unwrap();

        worker.start_worker(serde_json::Value::Null).await;

        let diagnostics_no_content = worker
            .run_diagnostic(TextDocument::new(&uri, LanguageId::default(), None))
            .await
            .unwrap();

        assert_eq!(diagnostics_no_content.len(), 1);
        assert_eq!(diagnostics_no_content[0].0, uri);
        assert_eq!(diagnostics_no_content[0].1.len(), 1);
        assert_eq!(
            diagnostics_no_content[0].1[0].message,
            Message::String("Fake diagnostic for content: <no content>".to_string())
        );

        let diagnostics_with_content = worker
            .run_diagnostic(TextDocument::new(
                &uri,
                LanguageId::default(),
                Some(Arc::from("helloworld")),
            ))
            .await
            .unwrap();

        assert_eq!(diagnostics_with_content.len(), 1);
        assert_eq!(diagnostics_with_content[0].0, uri);
        assert_eq!(diagnostics_with_content[0].1.len(), 1);
        assert_eq!(
            diagnostics_with_content[0].1[0].message,
            Message::String("Fake diagnostic for content: helloworld".to_string())
        );

        let no_diagnostics = worker
            .run_diagnostic(TextDocument::new(
                &Uri::from_str("file:///root/unknown.file").unwrap(),
                LanguageId::default(),
                None,
            ))
            .await
            .unwrap();

        assert_eq!(no_diagnostics, []);

        let error = worker
            .run_diagnostic(TextDocument::new(
                &Uri::from_str("file:///root/error.config").unwrap(),
                LanguageId::default(),
                None,
            ))
            .await
            .unwrap_err();

        assert_eq!(error, "Fake diagnostic error");
    }

    #[tokio::test]
    async fn test_run_diagnostic_on_change() {
        let worker = WorkspaceWorker::new(
            Uri::from_str("file:///root/").unwrap(),
            create_builder(),
            DiagnosticMode::None,
        );
        let uri = Uri::from_str("file:///root/diagnostics.config").unwrap();

        worker.start_worker(serde_json::Value::Null).await;

        let diagnostics_no_content = worker
            .run_diagnostic_on_change(TextDocument::new(&uri, LanguageId::default(), None))
            .await
            .unwrap();

        assert_eq!(diagnostics_no_content.len(), 1);
        assert_eq!(diagnostics_no_content[0].0, uri);
        assert_eq!(diagnostics_no_content[0].1.len(), 1);
        assert_eq!(
            diagnostics_no_content[0].1[0].message,
            Message::String("Fake diagnostic for content: <no content>".to_string())
        );

        let diagnostics_with_content = worker
            .run_diagnostic_on_change(TextDocument::new(
                &uri,
                LanguageId::default(),
                Some(Arc::from("helloworld")),
            ))
            .await
            .unwrap();

        assert_eq!(diagnostics_with_content.len(), 1);
        assert_eq!(diagnostics_with_content[0].0, uri);
        assert_eq!(diagnostics_with_content[0].1.len(), 1);
        assert_eq!(
            diagnostics_with_content[0].1[0].message,
            Message::String("Fake diagnostic for content: helloworld".to_string())
        );

        let no_diagnostics = worker
            .run_diagnostic_on_change(TextDocument::new(
                &Uri::from_str("file:///root/unknown.file").unwrap(),
                LanguageId::default(),
                None,
            ))
            .await
            .unwrap();

        assert_eq!(no_diagnostics, []);

        let error = worker
            .run_diagnostic_on_change(TextDocument::new(
                &Uri::from_str("file:///root/error.config").unwrap(),
                LanguageId::default(),
                None,
            ))
            .await
            .unwrap_err();

        assert_eq!(error, "Fake diagnostic error");
    }

    #[tokio::test]
    async fn test_run_diagnostic_on_save() {
        let worker = WorkspaceWorker::new(
            Uri::from_str("file:///root/").unwrap(),
            create_builder(),
            DiagnosticMode::None,
        );
        let uri = Uri::from_str("file:///root/diagnostics.config").unwrap();
        worker.start_worker(serde_json::Value::Null).await;

        let diagnostics_no_content = worker
            .run_diagnostic_on_save(TextDocument::new(&uri, LanguageId::default(), None))
            .await
            .unwrap();

        assert_eq!(diagnostics_no_content.len(), 1);
        assert_eq!(diagnostics_no_content[0].0, uri);
        assert_eq!(diagnostics_no_content[0].1.len(), 1);
        assert_eq!(
            diagnostics_no_content[0].1[0].message,
            Message::String("Fake diagnostic for content: <no content>".to_string())
        );

        let diagnostics_with_content = worker
            .run_diagnostic_on_save(TextDocument::new(
                &uri,
                LanguageId::default(),
                Some(Arc::from("helloworld")),
            ))
            .await
            .unwrap();

        assert_eq!(diagnostics_with_content.len(), 1);
        assert_eq!(diagnostics_with_content[0].0, uri);
        assert_eq!(diagnostics_with_content[0].1.len(), 1);
        assert_eq!(
            diagnostics_with_content[0].1[0].message,
            Message::String("Fake diagnostic for content: helloworld".to_string())
        );

        let no_diagnostics = worker
            .run_diagnostic_on_save(TextDocument::new(
                &Uri::from_str("file:///root/unknown.file").unwrap(),
                LanguageId::default(),
                None,
            ))
            .await
            .unwrap();

        assert_eq!(no_diagnostics, []);

        let error = worker
            .run_diagnostic_on_save(TextDocument::new(
                &Uri::from_str("file:///root/error.config").unwrap(),
                LanguageId::default(),
                None,
            ))
            .await
            .unwrap_err();

        assert_eq!(error, "Fake diagnostic error");
    }

    #[tokio::test]
    async fn test_cancel_outdated_diagnostic_run() {
        use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
        use std::time::Duration;
        use tokio::sync::Notify;
        use tower_lsp_server::gen_lsp_types::Diagnostic;

        use crate::{
            DiagnosticCancelToken, DiagnosticResult, DiagnosticRunError, Tool, ToolBuildResult,
        };

        struct SlowCancellableTool {
            started_v1: Arc<Notify>,
            on_cancel_called: Arc<AtomicBool>,
            active_runs: Arc<AtomicUsize>,
            max_concurrent: Arc<AtomicUsize>,
        }

        impl ToolBuilder for SlowCancellableTool {
            fn build(&self, _root_uri: &Uri, _options: serde_json::Value) -> ToolBuildResult {
                ToolBuildResult {
                    tool: Box::new(Self {
                        started_v1: Arc::clone(&self.started_v1),
                        on_cancel_called: Arc::clone(&self.on_cancel_called),
                        active_runs: Arc::clone(&self.active_runs),
                        max_concurrent: Arc::clone(&self.max_concurrent),
                    }),
                    client_messages: Vec::new(),
                }
            }
        }

        impl Tool for SlowCancellableTool {
            fn handle_configuration_change(
                &self,
                _builder: &dyn crate::ToolBuilder,
                _root_uri: &Uri,
                _old_options_json: &serde_json::Value,
                _new_options_json: serde_json::Value,
            ) -> crate::ToolRestartChanges {
                crate::ToolRestartChanges {
                    tool: None,
                    watch_patterns: None,
                    client_messages: Vec::new(),
                }
            }

            fn get_watcher_patterns(
                &self,
                _options: serde_json::Value,
            ) -> Vec<tower_lsp_server::gen_lsp_types::Pattern> {
                Vec::new()
            }

            fn handle_watched_file_change(
                &self,
                _builder: &dyn crate::ToolBuilder,
                _changed_uri: &Uri,
                _root_uri: &Uri,
                _options: serde_json::Value,
            ) -> crate::ToolRestartChanges {
                crate::ToolRestartChanges {
                    tool: None,
                    watch_patterns: None,
                    client_messages: Vec::new(),
                }
            }

            fn run_diagnostic_cancellable(
                &self,
                document: TextDocument,
                cancel: &DiagnosticCancelToken,
            ) -> DiagnosticResult {
                let current = self.active_runs.fetch_add(1, Ordering::SeqCst) + 1;
                self.max_concurrent.fetch_max(current, Ordering::SeqCst);

                let text = document.text.as_deref().unwrap_or("");
                if text == "v1" {
                    let flag = Arc::clone(&self.on_cancel_called);
                    cancel.on_cancel(move || {
                        flag.store(true, Ordering::SeqCst);
                    });
                    self.started_v1.notify_one();
                    for _ in 0..200 {
                        if cancel.is_cancelled() {
                            self.active_runs.fetch_sub(1, Ordering::SeqCst);
                            return Ok(Vec::new());
                        }
                        std::thread::sleep(Duration::from_millis(5));
                    }
                }

                self.active_runs.fetch_sub(1, Ordering::SeqCst);
                Ok(vec![(
                    document.uri.clone(),
                    vec![Diagnostic {
                        message: tower_lsp_server::gen_lsp_types::Message::String(text.to_string()),
                        ..Default::default()
                    }],
                )])
            }
        }

        let started_v1 = Arc::new(Notify::new());
        let on_cancel_called = Arc::new(AtomicBool::new(false));
        let active_runs = Arc::new(AtomicUsize::new(0));
        let max_concurrent = Arc::new(AtomicUsize::new(0));

        let builder = Arc::new(SlowCancellableTool {
            started_v1: Arc::clone(&started_v1),
            on_cancel_called: Arc::clone(&on_cancel_called),
            active_runs,
            max_concurrent: Arc::clone(&max_concurrent),
        });
        let worker = Arc::new(WorkspaceWorker::new(
            Uri::from_str("file:///root").unwrap(),
            builder,
            DiagnosticMode::Pull,
        ));
        worker.start_worker(serde_json::Value::Null).await;

        let uri = Uri::from_str("file:///root/app.ts").unwrap();
        let w1 = Arc::clone(&worker);
        let uri1 = uri.clone();
        let h1 = tokio::spawn(async move {
            w1.run_diagnostic_cancellable(TextDocument::new(
                &uri1,
                LanguageId::default(),
                Some(Arc::from("v1")),
            ))
            .await
        });

        started_v1.notified().await;

        let h2 = tokio::spawn(async move {
            worker
                .run_diagnostic_cancellable(TextDocument::new(
                    &uri,
                    LanguageId::default(),
                    Some(Arc::from("v2")),
                ))
                .await
        });

        let res1 = h1.await.unwrap();
        let res2 = h2.await.unwrap().unwrap();

        assert_eq!(res1, Err(DiagnosticRunError::Cancelled));
        assert!(on_cancel_called.load(Ordering::SeqCst));
        assert_eq!(max_concurrent.load(Ordering::SeqCst), 1);
        assert_eq!(res2[0].1[0].message, "v2".into());
    }

    #[tokio::test]
    async fn test_drop_diagnostic_future_cancels_in_flight() {
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::time::Duration;
        use tokio::sync::Notify;

        use crate::{DiagnosticCancelToken, DiagnosticResult, Tool, ToolBuildResult};

        struct BlockingTool {
            started: Arc<Notify>,
            cancelled: Arc<AtomicBool>,
        }

        impl ToolBuilder for BlockingTool {
            fn build(&self, _root_uri: &Uri, _options: serde_json::Value) -> ToolBuildResult {
                ToolBuildResult {
                    tool: Box::new(Self {
                        started: Arc::clone(&self.started),
                        cancelled: Arc::clone(&self.cancelled),
                    }),
                    client_messages: Vec::new(),
                }
            }
        }

        impl Tool for BlockingTool {
            fn handle_configuration_change(
                &self,
                _builder: &dyn crate::ToolBuilder,
                _root_uri: &Uri,
                _old_options_json: &serde_json::Value,
                _new_options_json: serde_json::Value,
            ) -> crate::ToolRestartChanges {
                crate::ToolRestartChanges {
                    tool: None,
                    watch_patterns: None,
                    client_messages: Vec::new(),
                }
            }

            fn get_watcher_patterns(
                &self,
                _options: serde_json::Value,
            ) -> Vec<tower_lsp_server::gen_lsp_types::Pattern> {
                Vec::new()
            }

            fn handle_watched_file_change(
                &self,
                _builder: &dyn crate::ToolBuilder,
                _changed_uri: &Uri,
                _root_uri: &Uri,
                _options: serde_json::Value,
            ) -> crate::ToolRestartChanges {
                crate::ToolRestartChanges {
                    tool: None,
                    watch_patterns: None,
                    client_messages: Vec::new(),
                }
            }

            fn run_diagnostic_cancellable(
                &self,
                _document: TextDocument,
                cancel: &DiagnosticCancelToken,
            ) -> DiagnosticResult {
                let flag = Arc::clone(&self.cancelled);
                cancel.on_cancel(move || {
                    flag.store(true, Ordering::SeqCst);
                });
                self.started.notify_one();
                for _ in 0..200 {
                    if cancel.is_cancelled() {
                        return Ok(Vec::new());
                    }
                    std::thread::sleep(Duration::from_millis(5));
                }
                Ok(Vec::new())
            }
        }

        let started = Arc::new(Notify::new());
        let cancelled = Arc::new(AtomicBool::new(false));
        let worker = WorkspaceWorker::new(
            Uri::from_str("file:///root").unwrap(),
            Arc::new(BlockingTool {
                started: Arc::clone(&started),
                cancelled: Arc::clone(&cancelled),
            }),
            DiagnosticMode::Pull,
        );
        worker.start_worker(serde_json::Value::Null).await;

        let uri = Uri::from_str("file:///root/app.ts").unwrap();
        let mut fut = Box::pin(worker.run_diagnostic_cancellable(TextDocument::new(
            &uri,
            LanguageId::default(),
            Some(Arc::from("code")),
        )));

        tokio::select! {
            _ = &mut fut => panic!("future should not complete before cancellation"),
            () = started.notified() => {}
        }

        drop(fut);
        assert!(cancelled.load(Ordering::SeqCst));
    }
}
