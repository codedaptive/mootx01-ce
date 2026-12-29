//! `V2MemoryMutationOutcome`: what a typed memory mutation did.

/// What a typed memory mutation did. The three tombstone values are the closed
/// `outcome` vocabulary of `moot_erase_memory` (wire `tombstoned`,
/// `tombstoned_partially`, `nothing_tombstoned`): `Tombstoned` when the whole lineage
/// within reach was tombstoned, `TombstonedPartially` when the target was
/// tombstoned but a sibling was refused or skipped, `NothingTombstoned` when
/// the target itself was skipped above the caller's unlock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum V2MemoryMutationOutcome { Updated, Withdrawn, Tombstoned, TombstonedPartially, NothingTombstoned, Confirmed, Moved, Linked, TunnelAccepted, TunnelEndorsed, TunnelRejected }
