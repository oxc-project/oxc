use std::sync::atomic::{AtomicU64, Ordering};

use tower_lsp_server::gen_lsp_types::Uri;

use crate::ConcurrentHashMap;

/// Tracks the `resultId`s handed out with pulled diagnostic reports.
///
/// A tool that only produces new diagnostics on save (see [`Tool::diagnostics_only_on_save`](crate::Tool::diagnostics_only_on_save))
/// still receives a `textDocument/diagnostic` request after every change from clients using the pull model.
/// The server answers those requests with an `unchanged` report as long as the client's `previousResultId`
/// is still the current result ID of the document.
///
/// The result ID of a document changes when:
/// - the document is opened or saved ([`invalidate`](Self::invalidate)), or
/// - the diagnostics of all documents may have changed, for example after a configuration change ([`invalidate_all`](Self::invalidate_all)).
#[derive(Default)]
pub struct DiagnosticResultIds {
    /// Incremented when the diagnostics of all documents may have changed.
    epoch: AtomicU64,
    /// Source of unique per-document versions.
    next_version: AtomicU64,
    /// The current version of each document, changed when it is opened or saved.
    documents: ConcurrentHashMap<Uri, u64>,
}

impl DiagnosticResultIds {
    /// The current result ID for the given document.
    pub fn get(&self, uri: &Uri) -> String {
        let epoch = self.epoch.load(Ordering::Relaxed);
        let version = self.documents.pin().get(uri).copied().unwrap_or_default();
        format!("{epoch}:{version}")
    }

    /// Give the document a new result ID, so the next pull runs the diagnostics again.
    pub fn invalidate(&self, uri: &Uri) {
        let version = self.next_version.fetch_add(1, Ordering::Relaxed) + 1;
        self.documents.pin().insert(uri.clone(), version);
    }

    /// Give every document a new result ID, so the next pull of each document runs the diagnostics again.
    pub fn invalidate_all(&self) {
        self.epoch.fetch_add(1, Ordering::Relaxed);
    }

    /// Forget the result ID of a closed document.
    pub fn remove(&self, uri: &Uri) {
        self.documents.pin().remove(uri);
    }
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use tower_lsp_server::gen_lsp_types::Uri;

    use super::DiagnosticResultIds;

    #[test]
    fn test_result_id_changes_on_invalidate() {
        let ids = DiagnosticResultIds::default();
        let uri = Uri::from_str("file:///path/to/file.js").unwrap();
        let other = Uri::from_str("file:///path/to/other.js").unwrap();

        let first = ids.get(&uri);
        assert_eq!(first, ids.get(&uri));

        ids.invalidate(&uri);
        let second = ids.get(&uri);
        assert_ne!(first, second);

        // other documents keep their result ID
        let other_id = ids.get(&other);
        ids.invalidate(&uri);
        assert_eq!(other_id, ids.get(&other));
    }

    #[test]
    fn test_result_id_changes_on_invalidate_all() {
        let ids = DiagnosticResultIds::default();
        let uri = Uri::from_str("file:///path/to/file.js").unwrap();
        let other = Uri::from_str("file:///path/to/other.js").unwrap();
        ids.invalidate(&uri);

        let uri_id = ids.get(&uri);
        let other_id = ids.get(&other);
        ids.invalidate_all();
        assert_ne!(uri_id, ids.get(&uri));
        assert_ne!(other_id, ids.get(&other));
    }

    #[test]
    fn test_result_id_changes_on_reopen() {
        let ids = DiagnosticResultIds::default();
        let uri = Uri::from_str("file:///path/to/file.js").unwrap();

        ids.invalidate(&uri);
        let before_close = ids.get(&uri);
        ids.remove(&uri);
        ids.invalidate(&uri);
        assert_ne!(before_close, ids.get(&uri));
    }
}
