//! ChangeOrigin: whether a change is a local write or an inbound sync application.

/// Origin of a `TableChange` — identifies whether the write was a local
/// user-initiated change or an inbound sync application.
///
/// ConvergenceKit's outbound observer (`record_outbound`) discards changes
/// with `SyncApply` origin to prevent the multi-device echo loop where
/// `apply_inbound` writes re-enter the outbound queue and are pushed back
/// to the originating peer (I-10).
///
/// Federation uses the same mechanism:
/// `upsert_sync`/`insert_sync`/`delete_sync`, which stamp `SyncApply` at emit
/// time in `InMemoryRowStore`. Observer workers check
/// `change.origin == SyncApply` — race-free, no TOCTOU window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ChangeOrigin {
    /// Default: a local, user-initiated write.
    #[default]
    Local,
    /// A write performed during `apply_inbound` — must NOT re-enter the
    /// outbound queue on the receiving peer.
    SyncApply,
}
