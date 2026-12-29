use super::JevKey;
use std::sync::Arc;

/// The key in force, read before each request: `None` once the estate's
/// switch is off or its key cleared, so a change stops requests at once in a
/// running server. The host reads the preferences table.
pub type JevKeySource = Arc<dyn Fn() -> Option<JevKey> + Send + Sync>;
