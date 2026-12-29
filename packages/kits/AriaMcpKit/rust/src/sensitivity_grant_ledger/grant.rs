//! `Grant`: one tier's live grant, its expiry and id.

use uuid::Uuid;

/// One tier's live grant: its expiry and the id minted when it was issued.
#[derive(Debug, Clone, Copy)]
pub(super) struct Grant {
    pub(super) until_ms: i64,
    pub(super) id: Uuid,
}
