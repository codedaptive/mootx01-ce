// word_class_table/seed_global_table.rs — seed_global_table, the startup seed of the live holder.

use super::{global_cell, load_with_precedence};
use std::path::Path;
use std::sync::Arc;

/// Seed the holder at process startup WITHOUT bumping the live-swap version.
/// Absolute writable artifacts are reconciled with the bundled version first:
/// a different version moves to `quarantine_dir` and is replaced by bundled bytes
/// without its learned tokens. Reconciliation is skipped for relative paths,
/// which resolve to the bundled fallback. A reconciliation or resolution failure
/// leaves the bundled seed from `global_cell()` live. Called once by `fdc_runtime`.
pub fn seed_global_table(artifact_path: &Path, quarantine_dir: &Path) {
    // Match load_writable_table's trust boundary before any filesystem mutation.
    if artifact_path.is_absolute() {
        if crate::pool_reducer::reconcile_writable_artifact(artifact_path, quarantine_dir).is_err() {
            return;
        }
    }
    if let Some(resolved) = load_with_precedence(artifact_path) {
        let mut guard = global_cell().write().expect("GLOBAL_TABLE write lock poisoned");
        *guard = Arc::new(resolved);
        // Version intentionally NOT bumped: this is the startup seed, not a
        // live in-session swap.
    }
}
