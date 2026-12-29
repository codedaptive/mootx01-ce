use super::{JevKey, JevKeySource};
use std::sync::Arc;

/// A key source that always answers `key`, which nothing can revoke: tests
/// only. A host passes a live source (AriaMcpKit `live_jev_key`).
pub fn jev_fixed_key(key: JevKey) -> JevKeySource { Arc::new(move || Some(key.clone())) }
