//! `session_for_rows`: the search of the live-session registry for the
//! session whose rows a participant holds.

use super::shadow_sessions::shadow_sessions;
use super::ShadowSession;
use persistence_kit::RowStore;
use std::sync::{Arc, Weak};

pub(super) fn session_for_rows(rows: &Arc<dyn RowStore>) -> Option<Arc<ShadowSession>> {
    let mut sessions = shadow_sessions().lock().unwrap_or_else(|p| p.into_inner());
    sessions.retain(|session| session.strong_count() > 0);
    sessions.iter().filter_map(Weak::upgrade).find(|session| {
        session.wrapper.get().and_then(Weak::upgrade)
            .is_some_and(|wrapper| Arc::ptr_eq(&wrapper, rows))
    })
}
