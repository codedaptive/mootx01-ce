// audit/log/unified_audit_log.rs — the grow-only audit entry set and its
// structural equality. Its ingress and query impl blocks live in the
// `unified_audit_log/` folder beside this file.

use std::collections::BTreeMap;

use super::UnifiedAuditEntry;

mod ingress;
mod queries;

/// Grow-only set of `UnifiedAuditEntry`. Set union, idempotent add.
///
/// `Eq`/`PartialEq` are hand-written below (not derived) so `rejected_count`
/// stays out of structural equality — see the `impl PartialEq` doc.
#[derive(Clone, Debug, Default)]
pub struct UnifiedAuditLog {
    entries: BTreeMap<[u8; 32], UnifiedAuditEntry>,
    /// Count of entries rejected on THIS log's ingress (`add` calls that
    /// failed the content-id check) since the log was constructed.
    ///
    /// Every `add` call that rejects an entry increments it, regardless of
    /// which caller invoked `add` (directly, via `with_entries`, or via
    /// `merge`). Monotonic for the lifetime of this value; NOT part of the
    /// CRDT state (excluded from `PartialEq`); not carried across `merge` —
    /// merging only re-adds entries that already survived the source log's
    /// own ingress, so a source log's rejections are not double-counted
    /// into the destination log.
    rejected_count: usize,
}

/// Structural equality over the G-Set only. `rejected_count` is
/// deliberately excluded: it is per-ingress-operation telemetry, not CRDT
/// state, and including it would break the convergence property tests
/// rely on (two logs holding the same entries must compare equal
/// regardless of how many rejected-entry `add` calls either one happened
/// to observe on the way there).
impl PartialEq for UnifiedAuditLog {
    fn eq(&self, other: &Self) -> bool {
        self.entries == other.entries
    }
}

impl Eq for UnifiedAuditLog {}
