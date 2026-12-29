use std::collections::BTreeMap;
use persistence_kit::TypedValue;
use crate::types::SyncResult;

/// `SyncManifest::outbound_decision` calls `permits_outbound` synchronously on the Federation
/// engine's observer worker thread; `SyncManifest::authorize_outbound` calls it on the thread
/// running `push`. It must return, and must not block on or call into the engine that owns this
/// manifest (`enable`, `disable`, `push` or `pull`): `disable` stops and joins the observer
/// workers, so an observer-thread `permits_outbound` waiting on the engine would hang `disable`.
pub trait OutboundSyncAuthorizing: Send + Sync {
    fn permits_outbound(&self, table: &str, values: &BTreeMap<String, TypedValue>) -> SyncResult<bool>;
}
