//! One manager session's provider state: its `moot_memory_list` cursors and
//! surfaced-recall ledger.

use std::sync::Arc;

use uuid::Uuid;

use crate::surfaced_recall_ledger::SurfacedRecallLedger;
use crate::v2::memory_list::MemoryListCursorStore;

/// One manager session's state.
pub(crate) struct Session {
    /// The session key as text: the session id's 32 lowercase hex digits.
    pub(crate) key: String,
    /// The estate the session first called against.
    pub(super) estate_id: Uuid,
    pub(crate) recall_ledger: SurfacedRecallLedger,
    pub(crate) cursors: Arc<MemoryListCursorStore>,
}
