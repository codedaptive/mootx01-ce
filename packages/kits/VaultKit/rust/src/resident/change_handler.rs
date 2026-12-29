//! `ChangeHandler`: the handler a `VaultWatcher` delivers one poll's changed
//! and deleted paths to.

use std::sync::Arc;

/// Receives one poll's changed and deleted vault-relative paths.
pub(super) type ChangeHandler = Arc<dyn Fn(Vec<String>, Vec<String>) + Send + Sync>;
