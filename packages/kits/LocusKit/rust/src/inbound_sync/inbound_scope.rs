use super::*;

/// Where an [`InboundRows`]' calls run, and so where R-7 learns whether the base
/// holds `erasure_ledger` (module doc): always before the transaction the ledger
/// is read in, never inside it.
pub(super) enum InboundScope {
    /// A direct (non-transaction) call. A sync write that carries a re-grade, is
    /// a drawers row (R-7 and S-3 read inside it), or is a drawer tombstone opens
    /// its own transaction on this storage; a drawers write or delete asks its
    /// `table_exists` for the ledger first, before that transaction opens.
    Direct(Arc<dyn Storage>),
    /// Inside a caller's block, which is already one transaction: the base's
    /// answer to `table_exists` for `erasure_ledger`, or the error it returned,
    /// asked by [`InboundSyncStorage`]'s `transaction` before the block's
    /// transaction opened. A drawers write or delete in the block reads it, and
    /// an error refuses that write with the probe's error.
    Transaction(StorageResult<bool>),
}
