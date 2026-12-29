use std::collections::HashMap;

use super::AuditEntry;

/// G-Set audit log. Pure CRDT semantics: only `add` and `merge`
/// mutate; everything else reads.
///
/// Wire format under `serde-support`:
/// `{"entries": [<AuditEntry>, ...]}` — array sorted by `id`
/// byte-lex for determinism. The internal HashMap keying is an
/// O(1)-dedup optimization and is not part of the wire format.
#[derive(Debug, Clone, Default)]
pub struct GSetAuditLog {
    /// Backing store keyed by content hash for O(1) dedupe.
    pub(super) entries: HashMap<[u8; 32], AuditEntry>,
}
