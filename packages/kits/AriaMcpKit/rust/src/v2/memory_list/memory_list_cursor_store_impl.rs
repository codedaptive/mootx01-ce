//! Lookup, insertion and eviction of memory list cursor sessions.

use std::collections::HashMap;
use std::sync::Mutex;

use uuid::Uuid;

use super::cursor_session::CursorSession;
use super::cursor_state::CursorState;
use super::memory_list_scope::MemoryListScope;
use super::{
    MemoryListAuthorization, MemoryListCursorStore, MemoryListError, CURSOR_MAX_PER_AUTHORIZATION,
    CURSOR_MAX_SERIALIZED_BYTES, CURSOR_MAX_SERVER_WIDE,
};

impl MemoryListCursorStore {
    pub(crate) fn new() -> Self {
        Self {
            state: Mutex::new(CursorState {
                sessions: HashMap::new(),
                serialized_bytes: 0,
            }),
        }
    }

    pub(super) fn lookup(
        &self,
        token: &str,
        authorization: &MemoryListAuthorization,
        scope: &MemoryListScope,
        now_millis: i64,
    ) -> Result<CursorSession, MemoryListError> {
        let mut state = self.state.lock().map_err(|_| {
            MemoryListError::operational(
                "cursor_unavailable",
                "Cursor storage is unavailable.",
                true,
            )
        })?;
        evict_expired(&mut state, now_millis);
        let session = state.sessions.get_mut(token).ok_or_else(|| {
            MemoryListError::operational(
                "cursor_expired",
                "The cursor expired or was evicted; restart moot_memory_list.",
                true,
            )
        })?;
        if session.authorization != *authorization || session.scope != *scope {
            return Err(MemoryListError::operational(
                "cursor_mismatch",
                "The cursor does not match this caller or list scope; restart moot_memory_list.",
                false,
            ));
        }
        session.last_used_at = now_millis;
        Ok(session.clone())
    }

    pub(super) fn insert(&self, session: CursorSession) -> Result<String, MemoryListError> {
        let mut state = self.state.lock().map_err(|_| {
            MemoryListError::operational(
                "cursor_unavailable",
                "Cursor storage is unavailable.",
                true,
            )
        })?;
        evict_expired(&mut state, session.created_at);
        while state
            .sessions
            .values()
            .filter(|existing| existing.authorization == session.authorization)
            .count()
            >= CURSOR_MAX_PER_AUTHORIZATION
        {
            evict_lru(&mut state, |existing| {
                existing.authorization == session.authorization
            });
        }
        while state.sessions.len() >= CURSOR_MAX_SERVER_WIDE
            || state
                .serialized_bytes
                .saturating_add(session.serialized_bytes())
                > CURSOR_MAX_SERIALIZED_BYTES
        {
            if state.sessions.is_empty() {
                return Err(MemoryListError::operational(
                    "cursor_limit",
                    "The cursor state exceeds the server limit; restart later.",
                    true,
                ));
            }
            evict_lru(&mut state, |_| true);
        }
        let token = Uuid::new_v4().hyphenated().to_string();
        state.serialized_bytes = state
            .serialized_bytes
            .saturating_add(session.serialized_bytes());
        state.sessions.insert(token.clone(), session);
        Ok(token)
    }
}

fn evict_expired(state: &mut CursorState, now_millis: i64) {
    let expired = state
        .sessions
        .iter()
        .filter_map(|(token, session)| (session.expires_at() <= now_millis).then(|| token.clone()))
        .collect::<Vec<_>>();
    for token in expired {
        if let Some(session) = state.sessions.remove(&token) {
            state.serialized_bytes = state
                .serialized_bytes
                .saturating_sub(session.serialized_bytes());
        }
    }
}

fn evict_lru(state: &mut CursorState, predicate: impl Fn(&CursorSession) -> bool) {
    let victim = state
        .sessions
        .iter()
        .filter(|(_, session)| predicate(session))
        .min_by_key(|(_, session)| session.last_used_at)
        .map(|(token, _)| token.clone());
    if let Some(token) = victim {
        if let Some(session) = state.sessions.remove(&token) {
            state.serialized_bytes = state
                .serialized_bytes
                .saturating_sub(session.serialized_bytes());
        }
    }
}
