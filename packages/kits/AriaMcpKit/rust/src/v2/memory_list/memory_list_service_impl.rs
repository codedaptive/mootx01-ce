//! Construction of `MemoryListService` and its one operation, `list`.

use serde_json::Value;
use uuid::Uuid;

use super::cursor_session::CursorSession;
use super::ordered_rows::ordered_rows;
use super::revision::revision;
use super::validate_snapshot::validate_snapshot;
use super::{
    MemoryListCursorStore, MemoryListError, MemoryListPage, MemoryListProjection, MemoryListRequest,
    MemoryListService, MemoryListSnapshotProvider, MemoryListSnapshotRow,
};

impl<P: MemoryListSnapshotProvider> MemoryListService<P> {
    pub fn new(provider: P, default_estate_id: Uuid) -> Self {
        Self::new_with_cursor_store(
            provider,
            default_estate_id,
            std::sync::Arc::new(MemoryListCursorStore::new()),
        )
    }

    /// Build a request service over a selected-surface-owned cursor store.
    /// The store contains opaque continuation state only, so sharing it does
    /// not retain a snapshot or cross an authorization binding.
    pub(crate) fn new_with_cursor_store(
        provider: P,
        default_estate_id: Uuid,
        cursors: std::sync::Arc<MemoryListCursorStore>,
    ) -> Self {
        Self {
            provider,
            cursors,
            default_estate_id,
        }
    }

    pub fn list(
        &self,
        request: MemoryListRequest,
        now_millis: i64,
    ) -> Result<MemoryListPage, MemoryListError> {
        let estate_id = request.estate_id.unwrap_or(self.default_estate_id);
        let authorization = self.provider.authorize(request.estate_id)?;
        self.provider.revalidate(&authorization)?;
        let snapshot = self.provider.capture_authorized_inventory(
            &authorization,
            &request.wing,
            request.room.as_deref(),
            request.filter,
        )?;
        validate_snapshot(&snapshot)?;
        self.provider.revalidate(&authorization)?;
        if snapshot.estate_id != estate_id {
            return Err(MemoryListError::operational(
                "inventory_unavailable",
                "The complete authorized memory inventory is unavailable.",
                true,
            ));
        }

        let scope = request.scope(estate_id);
        let rows = ordered_rows(snapshot.rows)?;
        let revision = revision(
            &authorization,
            &snapshot.authorization_generation,
            &scope,
            &rows,
        );
        let continuation = match request.cursor.as_deref() {
            None => None,
            Some(cursor) => {
                Some(
                    self.cursors
                        .lookup(cursor, &authorization, &scope, now_millis)?,
                )
            }
        };
        if let Some(cursor) = continuation.as_ref() {
            if cursor.revision != revision {
                return Err(MemoryListError::operational(
                    "cursor_stale",
                    "The inventory changed; restart moot_memory_list without the cursor.",
                    true,
                ));
            }
        }
        // The cursor names the last row the previous page returned; resume at
        // the row after it in the listing order. The revision check above means
        // the row set is unchanged, so the id is present; a missing id is refused
        // as stale rather than resumed from a guessed position.
        let start = match continuation.as_ref() {
            None => 0,
            Some(cursor) => {
                let position = rows
                    .iter()
                    .position(|row| row.memory_id == cursor.last_memory_id)
                    .ok_or_else(|| {
                        MemoryListError::operational(
                            "cursor_stale",
                            "The memory list changed; restart enumeration.",
                            true,
                        )
                    })?;
                position + 1
            }
        };
        let end = start.saturating_add(request.limit).min(rows.len());
        let memories = rows[start..end].iter().map(project).collect::<Vec<_>>();
        let has_more = end < rows.len();
        let next_cursor = if has_more {
            let last_memory_id = rows[end - 1].memory_id;
            Some(self.cursors.insert(CursorSession::new(
                authorization,
                scope,
                revision.clone(),
                last_memory_id,
                now_millis,
            ))?)
        } else {
            None
        };
        Ok(MemoryListPage {
            memories,
            has_more,
            next_cursor,
            revision,
        })
    }
}

fn project(row: &MemoryListSnapshotRow) -> MemoryListProjection {
    let mut value = row.projection.clone();
    value.insert(
        "memory_id".to_owned(),
        Value::String(row.memory_id.hyphenated().to_string()),
    );
    value
}
