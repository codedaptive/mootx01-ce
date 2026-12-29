//! Construction, expiry and size accounting of a cursor session.

use uuid::Uuid;

use super::cursor_session::CursorSession;
use super::memory_list_scope::MemoryListScope;
use super::{MemoryListAuthorization, CURSOR_TTL_MILLIS};

impl CursorSession {
    pub(super) fn new(
        authorization: MemoryListAuthorization,
        scope: MemoryListScope,
        revision: String,
        last_memory_id: Uuid,
        now_millis: i64,
    ) -> Self {
        Self {
            authorization,
            scope,
            revision,
            last_memory_id,
            created_at: now_millis,
            last_used_at: now_millis,
        }
    }

    pub(super) fn expires_at(&self) -> i64 {
        self.created_at.saturating_add(CURSOR_TTL_MILLIS)
    }

    pub(super) fn serialized_bytes(&self) -> usize {
        40 + self.authorization.caller_binding.len()
            + self.authorization.context_id.len()
            + self.authorization.policy_version.len()
            + self.scope.wing.len()
            + self.scope.room.as_ref().map_or(0, String::len)
            + self.revision.len()
    }
}
